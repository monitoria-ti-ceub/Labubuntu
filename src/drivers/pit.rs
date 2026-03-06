//! Programmable Interval Timer (PIT 8254)

use x86_64::structures::port::Port;

const PIT_CHANNEL_0: u16 = 0x40;
const PIT_CHANNEL_1: u16 = 0x41;
const PIT_CHANNEL_2: u16 = 0x42;
const PIT_CONTROL: u16 = 0x43;

const PIT_FREQUENCY: u32 = 1193182; // Hz
const PIT_DIVISOR: u32 = 1000; // 1000 Hz = 1ms

pub fn init() {
    set_pit_frequency(PIT_DIVISOR as u16);
}

pub fn set_pit_frequency(divisor: u16) {
    unsafe {
        // Set command byte: channel 0, both bytes, mode 2 (rate generator)
        let mut control = Port::new(PIT_CONTROL);
        control.write(0x34u8);

        // Set divisor
        let mut channel = Port::new(PIT_CHANNEL_0);
        channel.write((divisor & 0xFF) as u8);
        channel.write(((divisor >> 8) & 0xFF) as u8);
    }
}
