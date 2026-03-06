#!/bin/bash
# LABUBUNTU Development Setup Script

set -e

echo "╔════════════════════════════════════╗"
echo "║  LABUBUNTU Kernel Setup Script     ║"
echo "╚════════════════════════════════════╝"

# Check dependencies
echo ""
echo "[*] Checking dependencies..."

# Rust
if command -v rustc &> /dev/null; then
    echo "    ✓ Rust: $(rustc --version)"
else
    echo "    ✗ Rust not found. Install from https://rustup.rs"
    exit 1
fi

# Cargo
if command -v cargo &> /dev/null; then
    echo "    ✓ Cargo: $(cargo --version)"
else
    echo "    ✗ Cargo not found"
    exit 1
fi

# QEMU
if command -v qemu-system-x86_64 &> /dev/null; then
    echo "    ✓ QEMU: $(qemu-system-x86_64 --version | head -1)"
else
    echo "    ✗ QEMU not found"
    echo "    Install: sudo apt install qemu-system-x86"
fi

# GDB
if command -v gdb &> /dev/null; then
    echo "    ✓ GDB: $(gdb --version | head -1)"
else
    echo "    ⚠ GDB not found (optional)"
fi

echo ""
echo "[*] Setting up Rust target..."
rustup target add x86_64-unknown-none

echo ""
echo "[*] Installing Rust components..."
rustup component add rust-src
rustup component add rust-analyzer

echo ""
echo "╔════════════════════════════════════╗"
echo "║   Setup Complete! Ready to build   ║"
echo "╚════════════════════════════════════╝"
echo ""
echo "Next steps:"
echo "  1. cd labubuntu"
echo "  2. make build    # Compile kernel"
echo "  3. make run      # Run in QEMU"
echo ""
