# LABUBUNTU Development Guide

## Architecture Overview

```
┌─────────────────────────────────────────┐
│         User Application Layer          │
│  (Ring 3: Unprivileged Mode)            │
├─────────────────────────────────────────┤
│         System Call Interface (x86_64 ABI calling convention)
├─────────────────────────────────────────┤
│    LABUBUNTU Kernel (Rings 0-2)         │
│                                         │
│  ┌─────────────────────────────────┐   │
│  │   Process Management            │   │
│  │   • Process Table (256)          │   │
│  │   • Scheduler (RR)               │   │
│  │   • Context Switch               │   │
│  └─────────────────────────────────┘   │
│                                         │
│  ┌─────────────────────────────────┐   │
│  │   Memory Management             │   │
│  │   • Virtual Paging (4KB pages)  │   │
│  │   • Heap Manager                │   │
│  │   • Page Allocator              │   │
│  └─────────────────────────────────┘   │
│                                         │
│  ┌─────────────────────────────────┐   │
│  │   Interrupt & Exception Mgmt    │   │
│  │   • GDT (Descriptor Tables)      │   │
│  │   • IDT (Interrupt Handlers)     │   │
│  │   • ISRs (32 exceptions+IRQs)    │   │
│  └─────────────────────────────────┘   │
│                                         │
│  ┌─────────────────────────────────┐   │
│  │   I/O & Device Management       │   │
│  │   • Serial UART 16550           │   │
│  │   • PIC 8259 (Interrupt Ctrl)   │   │
│  │   • PIT 8254 (Timer)            │   │
│  └─────────────────────────────────┘   │
│                                         │
│  ┌─────────────────────────────────┐   │
│  │   File System                   │   │
│  │   • RAMDisk                      │   │
│  │   • Inode Management            │   │
│  │   • Basic I/O                   │   │
│  └─────────────────────────────────┘   │
│                                         │
└─────────────────────────────────────────┘
         ↓
┌─────────────────────────────────────────┐
│    x86_64 CPU Layer                      │
│  • Long Mode (64-bit)                    │
│  • Paging (4KB/2MB pages)                │
│  • Rings (0=kernel, 3=user)              │
│  • Interrupts & Exceptions               │
└─────────────────────────────────────────┘
```

## X86_64 Boot Sequence

```
1. BIOS/UEFI starts bootloader (Multiboot2 compatible)
   ↓
2. Bootloader sets up:
   - Loads kernel ELF binary
   - Enables long mode (64-bit)
   - Sets up GDT
   - Jumps to kernel_main()
   ↓
3. Kernel initializes:
   a) Setup GDT (Global Descriptor Table)
   b) Setup IDT (Interrupt Descriptor Table)
   c) Enable paging
   d) Initialize memory manager
   e) Initialize process manager
   f) Initialize device drivers
   g) Initialize filesystem
   h) Enable interrupts
   i) Create idle process
   j) Enter kernel loop (hlt)
```

## Adding New System Calls

### Step 1: Add syscall number

In `src/syscall/call_numbers.rs`:

```rust
pub const SYS_FORK: u64 = 57;
pub const SYS_MYFUNC: u64 = 500;  // Add new
```

### Step 2: Implement handler

In `src/syscall/dispatch.rs`:

```rust
fn sys_myfunc(ctx: &SyscallContext) -> u64 {
    let arg1 = ctx.rdi;
    let arg2 = ctx.rsi;
    
    // Implementation
    0 // Return value in RAX
}
```

### Step 3: Add to dispatcher

In `src/syscall/dispatch.rs` in `dispatch_syscall()`:

```rust
SYS_MYFUNC => sys_myfunc(ctx),
```

### Step 4: Use from user program

```c
// User code
long syscall(long number, ...);  // Via libc

// Or raw assembly:
mov $500, %rax    # syscall number
mov arg1, %rdi
mov arg2, %rsi
syscall
```

## Adding New Device Driver

### Step 1: Create driver module

New file: `src/drivers/mydevice.rs`

```rust
pub struct MyDevice {
    port_base: u16,
}

impl MyDevice {
    pub fn new(port: u16) -> Self {
        MyDevice { port_base: port }
    }
    
    pub fn read(&self) -> u32 {
        unsafe {
            Port::new(self.port_base).read()
        }
    }
    
    pub fn write(&self, value: u32) {
        unsafe {
            Port::new(self.port_base).write(value);
        }
    }
}

pub static DEVICE: Mutex<Option<MyDevice>> = Mutex::new(None);

pub fn init() {
    let device = MyDevice::new(0xXXXX);
    *DEVICE.lock() = Some(device);
}
```

### Step 2: Add to drivers module

In `src/drivers/mod.rs`:

```rust
pub mod mydevice;

pub fn init() {
    // ... existing code
    mydevice::init();
}
```

## Extending File System

### Current: Simple RAMDisk

To extend with persistent storage:

1. Add ext2/FAT32 support
2. Implement inode caching
3. Add journal/logging
4. Support multiple files/directories

### Example: Adding ext2 support

```rust
pub struct Ext2Superblock {
    total_inodes: u32,
    block_size: u32,
    // ... more fields
}

pub fn init_ext2(disk_image: &[u8]) -> bool {
    let sb: &Ext2Superblock = unsafe {
        &*(disk_image.as_ptr() as *const Ext2Superblock)
    };
    
    // Mount filesystem
    true
}
```

## Debugging Techniques

### 1. Serial Output

```rust
// Simple logging
println!("Debug message: {}", value);

// In interrupt:
unsafe {
    SERIAL1.lock().write_str("In interrupt\n").ok();
}
```

### 2. QEMU Monitor

```bash
# In QEMU monitor:
(qemu) info registers    # Show all registers
(qemu) info mem          # Memory info
(qemu) xp /10i 0xfffff800000001000  # Examine memory
```

### 3. GDB Debugging

```bash
# Terminal 1: Run QEMU with debug
make debug

# Terminal 2: Run GDB
gdb target/x86_64-unknown-none/release/kernel
(gdb) target remote :1234
(gdb) b kernel_main
(gdb) c
(gdb) si
(gdb) p $rax
(gdb) x/10i $rip
```

### 4. Breakpoints & Watchpoints

```
(gdb) b src/main.rs:42      # Line number
(gdb) b kernel_main         # Function
(gdb) b memory.rs:100 if x > 100   # Conditional
(gdb) watch $rsp            # Watch register
(gdb) commands 1
> silent
> printf "rax=%lx\n", $rax
> continue
> end
```

## Performance Optimization

### Compiler Flags

In `Cargo.toml`:
```toml
[profile.release]
opt-level = 3    # Maximum optimization
lto = true       # Link-time optimization
codegen-units = 1 # Better optimization
```

### Memory Optimization

- Use `#[inline]` for small functions
- Minimize allocations in hot paths
- Use stack allocation for small buffers
- Page-align critical structures

### CPU Optimization

- Use `hlt` instead of busy-waiting
- Batch interrupt processing
- Minimize context switches
- Cache frequently used data

## Multi-Core Support (Future)

To add SMP (symmetric multiprocessing):

1. Use ACPI/MADT to discover CPUs
2. Implement AP (Application Processor) boot
3. Setup per-CPU data structures
4. Implement synchronization primitives (spinlocks, mutexes)
5. Distribute work across cores

```rust
pub struct CPULocal {
    cpu_id: u32,
    local_timer: u64,
    process_queue: Vec<Process>,
}

static CPU_LOCAL: spin::Mutex<Vec<CPULocal>> = spin::Mutex::new(Vec::new());
```

## Code Style & Standards

### Naming Conventions

- Functions: `snake_case`
- Structs: `PascalCase`
- Constants: `SCREAMING_SNAKE_CASE`
- Modules: `snake_case`

### Documentation

```rust
/// Brief description on one line
/// 
/// Longer description explaining what the function does,
/// its parameters, return value, and any safety considerations.
///
/// # Arguments
/// * `param1` - Description of param1
///
/// # Returns
/// Description of return value
///
/// # Safety
/// This function is unsafe because...
///
/// # Examples
/// ```
/// let result = my_function(42);
/// ```
pub fn my_function(param1: u32) -> u32 {
    param1 * 2
}
```

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_memory_allocator() {
        let mut alloc = Allocator::new();
        let ptr = alloc.alloc(1024);
        assert!(ptr.is_some());
    }
}
```

Run with: `cargo test --target x86_64-unknown-none`

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add documentation & tests
5. Submit pull request

## References

- [OSDev Wiki](https://wiki.osdev.org/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [x86_64 Instruction Set](https://www.intel.com/content/www/us/en/developer/articles/technical/intel-sdm.html)
- [System V AMD64 ABI](https://refspecs.linuxbase.org/elf/x86_64-abi-0.99.pdf)
- [Linux Kernel](https://kernel.org/)

---

**Happy kernel hacking! 🚀**
