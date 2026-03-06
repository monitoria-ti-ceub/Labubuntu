//! RAMDisk File System (Simple in-memory filesystem)

use spin::Mutex;

const RAMDISK_SIZE: usize = 0x100000; // 1 MB
const MAX_FILES: usize = 256;

#[repr(C)]
pub struct Inode {
    pub inode_id: u32,
    pub size: u32,
    pub data: *mut u8,
}

pub struct RAMDisk {
    buffer: [u8; RAMDISK_SIZE],
    files: [Option<Inode>; MAX_FILES],
}

impl RAMDisk {
    pub fn new() -> Self {
        RAMDisk {
            buffer: [0; RAMDISK_SIZE],
            files: Default::default(),
        }
    }

    pub fn create_file(&mut self, name: &str, size: u32) -> Option<u32> {
        for i in 0..MAX_FILES {
            if self.files[i].is_none() {
                self.files[i] = Some(Inode {
                    inode_id: i as u32,
                    size,
                    data: self.buffer.as_mut_ptr(),
                });
                return Some(i as u32);
            }
        }
        None
    }

    pub fn read(&self, inode_id: u32, offset: u32, size: u32) -> Option<&[u8]> {
        if let Some(inode) = &self.files[inode_id as usize] {
            let start = offset as usize;
            let end = (offset + size) as usize;
            if end <= inode.size as usize {
                return Some(&self.buffer[start..end]);
            }
        }
        None
    }
}

lazy_static::lazy_static! {
    static ref RAMDISK: Mutex<RAMDisk> = {
        Mutex::new(RAMDisk::new())
    };
}

pub fn init() {
    // Initialize ramdisk
    let mut disk = RAMDISK.lock();
    disk.create_file("README", 512).ok();
}
