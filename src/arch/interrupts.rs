//! Interrupt Descriptor Table (IDT) e Handlers

use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};
use spin::Mutex;
use crate::println;

lazy_static::lazy_static! {
    static ref IDT: Mutex<InterruptDescriptorTable> = {
        let mut idt = InterruptDescriptorTable::new();
        
        // Exceptions
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.general_protection_fault.set_handler_fn(gpf_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);
        
        // Timer interrupt (IRQ 0)
        idt[32].set_handler_fn(timer_handler);
        
        // Keyboard (IRQ 1)
        idt[33].set_handler_fn(keyboard_handler);
        
        Mutex::new(idt)
    };
}

pub fn init() {
    IDT.lock().load();
}

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    println!("[INT] Breakpoint Exception");
    println!("{:#?}", stack_frame);
}

extern "x86-interrupt" fn gpf_handler(stack_frame: InterruptStackFrame, code: u64) {
    println!("[INT] General Protection Fault (code: {})", code);
    println!("{:#?}", stack_frame);
}

extern "x86-interrupt" fn page_fault_handler(stack_frame: InterruptStackFrame, error_code: u64) {
    println!("[INT] Page Fault (code: {:x})", error_code);
    println!("{:#?}", stack_frame);
}

extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    // Timer interrupt - não faz nada por enquanto
}

extern "x86-interrupt" fn keyboard_handler(_stack_frame: InterruptStackFrame) {
    // Keyboard interrupt - não faz nada por enquanto
}
