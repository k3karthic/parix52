//! [`DisplayDriver`] implementation for SSD1306 OLED displays.

use display_interface::AsyncWriteOnlyDataCommand;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use ssd1306::mode::{BufferedGraphicsModeAsync, DisplayConfigAsync};
use ssd1306::size::DisplaySizeAsync;

use super::super::DisplayDriver;

impl<DI, SIZE> DisplayDriver for ssd1306::Ssd1306Async<DI, SIZE, BufferedGraphicsModeAsync<SIZE>>
where
    DI: AsyncWriteOnlyDataCommand,
    SIZE: DisplaySizeAsync,
    Self: DrawTarget<Color = BinaryColor> + DisplayConfigAsync,
{
    async fn init(&mut self) {
        self.try_init().await.ok();
    }

    async fn apply_brightness(&mut self) {
        self.try_apply_brightness().await.ok();
    }

    async fn flush(&mut self) {
        self.try_flush().await.ok();
    }

    async fn try_init(&mut self) -> Result<(), ()> {
        DisplayConfigAsync::init(self).await.map_err(|_| ())?;
        self.try_apply_brightness().await
    }

    async fn try_apply_brightness(&mut self) -> Result<(), ()> {
        let level = match super::super::display_brightness() {
            0 => ssd1306::prelude::Brightness::DIMMEST,
            1 => ssd1306::prelude::Brightness::DIM,
            2 => ssd1306::prelude::Brightness::NORMAL,
            3 => ssd1306::prelude::Brightness::BRIGHT,
            _ => ssd1306::prelude::Brightness::BRIGHTEST,
        };
        self.set_brightness(level).await.map_err(|_| ())
    }

    async fn try_flush(&mut self) -> Result<(), ()> {
        ssd1306::Ssd1306Async::flush(self).await.map_err(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use core::cell::Cell;
    use std::rc::Rc;

    use display_interface::{AsyncWriteOnlyDataCommand, DataFormat, DisplayError};
    use ssd1306::{Ssd1306Async, prelude::*};

    use super::DisplayDriver;
    use crate::test_support::test_block_on;

    struct Interface(Rc<Cell<bool>>);

    impl AsyncWriteOnlyDataCommand for Interface {
        async fn send_commands(&mut self, _: DataFormat<'_>) -> Result<(), DisplayError> {
            if self.0.get() { Err(DisplayError::BusWriteError) } else { Ok(()) }
        }

        async fn send_data(&mut self, _: DataFormat<'_>) -> Result<(), DisplayError> {
            if self.0.get() { Err(DisplayError::BusWriteError) } else { Ok(()) }
        }
    }

    #[test]
    fn reports_bus_errors_on_initialization_and_flush() {
        test_block_on(async {
            let fail = Rc::new(Cell::new(true));
            let mut display = Ssd1306Async::new(Interface(fail.clone()), DisplaySize128x32, DisplayRotation::Rotate0)
                .into_buffered_graphics_mode();
            assert!(display.try_init().await.is_err());
            fail.set(false);
            assert!(display.try_init().await.is_ok());
            fail.set(true);
            assert!(display.try_flush().await.is_err());
            fail.set(false);
            assert!(display.try_init().await.is_ok());
            assert!(display.try_flush().await.is_ok());
        });
    }
}
