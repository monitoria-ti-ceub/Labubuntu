# Quick Start Guide - LABUBUNTU Kernel

## ⚡ 5-Minute Setup

### Prerequisites
```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install QEMU (for emulation)
# Ubuntu/Debian:
sudo apt install qemu-system-x86 qemu-utils

# macOS:
brew install qemu

# Windows: Download from https://www.qemu.org/download/windows/
```

### Build & Run

```bash
cd labubuntu

# Setup Rust target (first time only)
rustup target add x86_64-unknown-none

# Build kernel
make build

# Run in QEMU
make run
```

Expected output:
```
╔════════════════════════════════════╗
║    Welcome to LABUBUNTU Kernel     ║
║       v0.1.0 - x86_64 Micro       ║
╚════════════════════════════════════╝

[*] Initializing GDT...
    ✓ GDT initialized
[*] Initializing IDT...
    ✓ IDT initialized
...
════════ KERNEL INITIALIZATION COMPLETE ════════
[*] Kernel running...
```

## 🔧 Basic Commands

```bash
# Build only (don't run)
make build

# Run kernel (requires build)
make run

# Debug with GDB
make debug
# In another terminal:
gdb target/x86_64-unknown-none/release/kernel
(gdb) target remote :1234

# View documentation
make docs

# Clean build artifacts
make clean

# Code quality
make fmt       # Format
make clippy    # Lint
make check     # Type check
```

## 📚 Project Structure

```
labubuntu/
├── src/               # Kernel source
│   ├── main.rs       # Entry point
│   ├── arch/         # x86_64 specific
│   ├── mm/           # Memory management
│   ├── process/      # Process management
│   ├── fs/           # File system
│   └── drivers/      # Hardware drivers
├── bootloader/        # Boot stage
├── Makefile          # Build commands
├── Cargo.toml        # Dependencies
└── README.md         # Full documentation
```

## 🚀 First Modifications

### 1. Change kernel name

Edit `src/main.rs`:
```rust
println!("║    Welcome to MY KERNEL     ║");
```

### 2. Add debug message

In any kernel module:
```rust
println!("[DEBUG] My message: {}", value);
```

### 3. Add new syscall

In `src/syscall/dispatch.rs`:
```rust
SYS_MYFUNCTION => sys_myfunction(ctx),
```

Then implement:
```rust
fn sys_myfunction(ctx: &SyscallContext) -> u64 {
    42
}
```

## 🐛 Debugging Tips

### QEMU Monitor
Press `Ctrl+A` then `C` to enter QEMU monitor:
```
(qemu) info registers          # Show CPU state
(qemu) info mem                # Memory statistics
(qemu) xp /10i 0xffffffff8000f000  # Dump memory
(qemu) quit                    # Exit
```

### GDB Session
```bash
# Terminal 1: Start QEMU debug server
make debug

# Terminal 2: Connect GDB
gdb target/x86_64-unknown-none/release/kernel
(gdb) target remote :1234      # Connect to QEMU
(gdb) b kernel_main            # Break at main
(gdb) c                         # Continue
(gdb) si                        # Step instruction
(gdb) p $rax                    # Print register
(gdb) x/10i $rip               # Examine 10 instructions
```

### Panic Information

When kernel panics, you'll see:
```
╔════════════════════════════════════════╗
║         KERNEL PANIC OCCURRED          ║
╚════════════════════════════════════════╝

panicked at 'message', src/module.rs:42:10
```

## 📖 Learn More

- **Architecture Details**: See [ARCHITECTURE.md](ARCHITECTURE.md)
- **Development Guide**: See [DEVELOPMENT.md](DEVELOPMENT.md)
- **Full README**: See [README.md](README.md)

## 🆘 Troubleshooting

### QEMU not found
```bash
# Check installation
qemu-system-x86_64 --version

# Install: https://www.qemu.org/download/
```

### Build fails: "target not found"
```bash
rustup target add x86_64-unknown-none
cargo clean
make build
```

### Can't connect GDB
```bash
# Check QEMU is running with -s flag
# Wait a few seconds for socket to appear
# Try: telnet localhost 1234
```

### Kernel hangs on startup
- Check serial output (use `make run`, not `make debug`)
- Add `println!()` statements to find where it hangs
- Check memory layout in [ARCHITECTURE.md](ARCHITECTURE.md)

## 💡 Next Steps

1. **Understand Boot Process**: Read `bootloader/boot.asm`
2. **Explore Main Kernel**: Study `src/main.rs`
3. **Learn Architecture**: See [ARCHITECTURE.md](ARCHITECTURE.md)
4. **Add Features**: Follow [DEVELOPMENT.md](DEVELOPMENT.md)
5. **Contribute**: Submit pull requests!

## 🤝 Get Help

- Questions? Check [OSDev Wiki](https://wiki.osdev.org/)
- Need Rust help? Visit [Rust Book](https://doc.rust-lang.org/book/)
- Issues? File on GitHub

---

**Happy kernel development! 🎉**

### Quick Reference

| Task | Command |
|------|---------|
| Build | `make build` |
| Run | `make run` |
| Debug | `make debug` |
| Clean | `make clean` |
| Format | `make fmt` |
| Docs | `make docs` |

Press `Ctrl+A+X` to exit QEMU.
