//! Serial Console Driver (UART 16550)

use core::fmt::{self, Write};
use spin::Mutex;
use uart_16550::SerialPort;

lazy_static::lazy_static! {
    pub static ref SERIAL1: Mutex<SerialPort> = {
        let mut serial_port = unsafe {
            SerialPort::new(0x3F8) // COM1
        };
        serial_port.init();
        Mutex::new(serial_port)
    };
}

pub fn init() {
    lazy_static::lazy_static! {
        static ref INIT: spin::Once<()> = spin::Once::new();
    }
    INIT.call_once(|| {
        let _ = SERIAL1.lock();
    });
}

pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    SERIAL1.lock().write_fmt(args).unwrap();
}

pub struct DebugWriter;

impl Write for DebugWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        SERIAL1.lock().write_str(s)
    }
}
