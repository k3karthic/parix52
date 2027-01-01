use core::cell::RefCell;

use embassy_sync::blocking_mutex::{Mutex, raw::CriticalSectionRawMutex};
use embassy_usb_logger::ReceiverHandler;

#[derive(Default)]
struct CommandParser {
    buffer: [u8; 16],
    len: usize,
    overflow: bool,
}

impl CommandParser {
    fn feed(&mut self, data: &[u8]) -> bool {
        let mut sleep = false;
        for &byte in data {
            if byte == b'\n' {
                let line = &self.buffer[..self.len];
                let line = line.strip_suffix(b"\r").unwrap_or(line);
                sleep |= !self.overflow && line == b"sleep";
                self.len = 0;
                self.overflow = false;
            } else if self.len < self.buffer.len() && !self.overflow {
                self.buffer[self.len] = byte;
                self.len += 1;
            } else {
                self.overflow = true;
            }
        }
        sleep
    }
}

pub(super) struct CommandHandler {
    central: bool,
    parser: Mutex<CriticalSectionRawMutex, RefCell<CommandParser>>,
}

impl CommandHandler {
    pub(super) fn for_side(central: bool) -> Self {
        Self {
            central,
            parser: Mutex::new(RefCell::new(CommandParser::default())),
        }
    }
}

impl ReceiverHandler for CommandHandler {
    fn new() -> Self {
        Self::for_side(false)
    }

    async fn handle_data(&self, data: &[u8]) {
        let sleep = self.parser.lock(|parser| parser.borrow_mut().feed(data));
        if !sleep {
            return;
        }
        if !self.central {
            info!("debug: sleep command requires the central USB port");
            return;
        }
        #[cfg(feature = "_ble")]
        {
            info!("debug: sleep requested");
            crate::ble::sleep::request_sleep();
        }
        #[cfg(not(feature = "_ble"))]
        info!("debug: sleep manager unavailable");
    }
}

#[cfg(test)]
mod tests {
    use super::CommandParser;

    #[test]
    fn accepts_complete_and_fragmented_sleep_commands() {
        let mut parser = CommandParser::default();
        assert!(!parser.feed(b"sle"));
        assert!(parser.feed(b"ep\r\n"));
        assert!(parser.feed(b"unknown\nsleep\n"));
        assert!(!parser.feed(b"sleeping\n\n"));
    }

    #[test]
    fn rejects_overlong_lines_and_recovers() {
        let mut parser = CommandParser::default();
        assert!(!parser.feed(b"0123456789abcdef"));
        assert!(!parser.feed(b"sleep\n"));
        assert!(parser.feed(b"sleep\n"));
    }
}
