//! Global Descriptor Table (GDT)

use x86_64::structures::gdt::{GlobalDescriptorTable, Descriptor, SegmentSelector};
use x86_64::structures::tss::TaskStateSegment;
use x86_64::VirtAddr;
use spin::Mutex;

pub struct Selectors {
    pub code_selector: SegmentSelector,
    pub data_selector: SegmentSelector,
    pub tss_selector: SegmentSelector,
}

lazy_static::lazy_static! {
    static ref GDT: Mutex<GlobalDescriptorTable> = {
        let mut gdt = GlobalDescriptorTable::new();
        
        // Kernel code e data
        gdt.add_entry(Descriptor::kernel_code_segment());
        gdt.add_entry(Descriptor::kernel_data_segment());
        
        // User code e data
        gdt.add_entry(Descriptor::user_code_segment());
        gdt.add_entry(Descriptor::user_data_segment());
        
        Mutex::new(gdt)
    };
    
    static ref TSS: TaskStateSegment = {
        let mut tss = TaskStateSegment::new();
        // Configurar IST para exception handler
        tss.interrupt_stack_table[0] = VirtAddr::new(0xffffffff80010000);
        tss
    };
}

pub fn init() {
    let mut gdt = GDT.lock();
    gdt.add_entry(Descriptor::tss_segment(&TSS));
    
    let code_sel = SegmentSelector(1 << 3); // Índice 1
    let data_sel = SegmentSelector(2 << 3); // Índice 2
    
    gdt.load();
    
    unsafe {
        x86_64::instructions::segmentation::set_cs(code_sel);
        x86_64::instructions::segmentation::load_ss(data_sel);
    }
}
