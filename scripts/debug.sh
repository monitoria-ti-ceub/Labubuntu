#!/bin/bash
# LABUBUNTU Debug in QEMU with GDB

KERNEL="${1:-target/x86_64-unknown-none/release/kernel}"

if [ ! -f "$KERNEL" ]; then
    echo "Error: Kernel not found at $KERNEL"
    echo "Build with: make build"
    exit 1
fi

echo "╔════════════════════════════════════╗"
echo "║   LABUBUNTU Kernel Debugger       ║"
echo "╚════════════════════════════════════╝"
echo ""
echo "Starting QEMU with GDB stub..."
echo "In another terminal, run:"
echo "  gdb $KERNEL"
echo "  (gdb) target remote :1234"
echo ""

qemu-system-x86_64 \
    -kernel "$KERNEL" \
    -m 256M \
    -serial stdio \
    -display none \
    -s -S \
    -monitor telnet:localhost:55555,server,nowait
