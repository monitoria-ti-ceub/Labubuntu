#!/bin/bash
# LABUBUNTU Run in QEMU

KERNEL="${1:-target/x86_64-unknown-none/release/kernel}"

if [ ! -f "$KERNEL" ]; then
    echo "Error: Kernel not found at $KERNEL"
    echo "Build with: make build"
    exit 1
fi

echo "Starting LABUBUNTU kernel in QEMU..."
echo "Press Ctrl+A then X to exit QEMU"
echo ""

qemu-system-x86_64 \
    -kernel "$KERNEL" \
    -m 256M \
    -serial stdio \
    -display none \
    -netdev user,id=net \
    -device e1000,netdev=net
