//! Programmable Interrupt Controller (PIC 8259)

use x86_64::structures::port::Port;

const PIC1_COMMAND: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;
const PIC2_COMMAND: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

const ICW1_ICW4: u8 = 0x01;
const ICW1_SINGLE: u8 = 0x02;
const ICW1_INTERVAL4: u8 = 0x04;
const ICW1_LEVEL: u8 = 0x08;
const ICW1_INIT: u8 = 0x10;

const ICW4_8086: u8 = 0x01;
const ICW4_AUTO: u8 = 0x02;
const ICW4_BUF_SLAVE: u8 = 0x08;
const ICW4_BUF_MASTER: u8 = 0x0C;
const ICW4_SFNM: u8 = 0x10;

const PIC1_OFFSET: u8 = 32;
const PIC2_OFFSET: u8 = 40;

pub fn init() {
    remap_pic(PIC1_OFFSET, PIC2_OFFSET);
    disable_pic();
}

pub fn remap_pic(offset1: u8, offset2: u8) {
    unsafe {
        let mut cmd1 = Port::new(PIC1_COMMAND);
        let mut data1 = Port::new(PIC1_DATA);
        let mut cmd2 = Port::new(PIC2_COMMAND);
        let mut data2 = Port::new(PIC2_DATA);

        let mask1 = data1.read();
        let mask2 = data2.read();

        cmd1.write(ICW1_INIT | ICW1_ICW4);
        cmd2.write(ICW1_INIT | ICW1_ICW4);

        data1.write(offset1);
        data2.write(offset2);

        data1.write(4);
        data2.write(2);

        data1.write(ICW4_8086);
        data2.write(ICW4_8086);

        data1.write(mask1);
        data2.write(mask2);
    }
}

pub fn disable_pic() {
    unsafe {
        Port::new(PIC1_DATA).write(0xFF);
        Port::new(PIC2_DATA).write(0xFF);
    }
}
