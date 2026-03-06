//! Inode Structure

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Inode {
    pub inode_number: u32,
    pub size: u32,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub links_count: u32,
    pub blocks: [u32; 15],
}

impl Inode {
    pub fn new(number: u32) -> Self {
        Inode {
            inode_number: number,
            size: 0,
            mode: 0,
            uid: 0,
            gid: 0,
            links_count: 1,
            blocks: [0; 15],
        }
    }

    pub fn is_directory(&self) -> bool {
        (self.mode & 0o40000) != 0
    }

    pub fn is_file(&self) -> bool {
        (self.mode & 0o100000) != 0
    }
}
