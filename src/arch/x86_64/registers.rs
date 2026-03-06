//! x86_64 Register utilities

use x86_64::registers::control::Cr3;

/// Retorna o diretório de paginação atual
pub fn get_page_table() -> u64 {
    let (table, _level) = Cr3::read();
    table.start_address().as_u64()
}

/// Set CR3 para novo diretório de paginação
pub fn set_page_table(addr: u64) {
    use x86_64::PhysAddr;
    use x86_64::structures::paging::PhysFrame;
    
    let frame = PhysFrame::containing_address(PhysAddr::new(addr));
    unsafe {
        Cr3::write(frame, Cr3::read().1);
    }
}
