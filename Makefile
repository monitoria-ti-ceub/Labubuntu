.PHONY: build run clean debug help docs

# Configurações
TARGET = x86_64-unknown-none
KERNEL_NAME = kernel
CARGO = cargo
RUSTFLAGS = -C link-arg=-Tbootloader/kernel.ld

# Dirs
SRC = src
BUILD_DIR = target/$(TARGET)/release

help:
	@echo "╔════════════════════════════════════╗"
	@echo "║    LABUBUNTU Kernel Build System   ║"
	@echo "╚════════════════════════════════════╝"
	@echo ""
	@echo "Targets:"
	@echo "  make build     - Compilar kernel"
	@echo "  make run       - Executar em QEMU"
	@echo "  make debug     - Debug no QEMU + GDB"
	@echo "  make clean     - Limpar build"
	@echo "  make docs      - Gerar documentação"
	@echo "  make iso       - Criar ISO bootável"

build:
	@echo "[*] Building LABUBUNTU kernel..."
	RUSTFLAGS="$(RUSTFLAGS)" $(CARGO) build --release --target $(TARGET)
	@echo "[✓] Build complete: $(BUILD_DIR)/kernel"

run: build
	@echo "[*] Running LABUBUNTU in QEMU..."
	@qemu-system-x86_64 \
		-kernel $(BUILD_DIR)/kernel \
		-m 256M \
		-serial stdio \
		-display none

debug: build
	@echo "[*] Starting QEMU with GDB support..."
	@qemu-system-x86_64 \
		-kernel $(BUILD_DIR)/kernel \
		-m 256M \
		-serial stdio \
		-display none \
		-s -S &
	@echo "[*] Connect with: gdb -ex 'target remote :1234' $(BUILD_DIR)/kernel"

clean:
	$(CARGO) clean
	@echo "[✓] Clean complete"

docs:
	@echo "[*] Generating documentation..."
	$(CARGO) doc --no-deps --open

iso: build
	@echo "[*] Creating bootable ISO..."
	@mkdir -p iso/boot/grub
	@cp $(BUILD_DIR)/kernel iso/boot/
	@echo 'menuentry "LABUBUNTU" { multiboot /boot/kernel }' > iso/boot/grub/grub.cfg
	@grub-mkrescue -o labubuntu.iso iso/
	@echo "[✓] ISO created: labubuntu.iso"

check:
	@echo "[*] Checking code..."
	$(CARGO) check --target $(TARGET)

fmt:
	@echo "[*] Formatting code..."
	$(CARGO) fmt

clippy:
	@echo "[*] Running clippy..."
	$(CARGO) clippy --target $(TARGET)

test:
	@echo "[*] Running tests..."
	$(CARGO) test --target $(TARGET)

.DEFAULT_GOAL := help
