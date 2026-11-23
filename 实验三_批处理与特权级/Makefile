export RUSTC_BOOTSTRAP := 1

SBI ?= opensbi
BOOTLOADER := ../bootloader/$(SBI).bin
KERNEL_ENTRY_PA := 0x80200000
OBJCOPY := rust-objcopy --binary-architecture=riscv64
DOCKER_IMAGE ?= myopeneuler
DOCKER_OPENSBI ?= /usr/local/share/qemu/opensbi-riscv64-generic-fw_dynamic.bin
HOST_DIR ?= $(CURDIR)
KERNEL_BIN := os/target/riscv64gc-unknown-none-elf/release/os.bin

all: build

user:
	@$(MAKE) -C user build

kernel: user
	@$(MAKE) -C os build

build: kernel

run: build
	@qemu-system-riscv64 \
		-machine virt \
		-nographic \
		-bios $(BOOTLOADER) \
		-kernel $(KERNEL_BIN)

run-docker: build
	@docker run --rm -v "$(HOST_DIR):/workspace" -w /workspace $(DOCKER_IMAGE) \
		qemu-system-riscv64 -machine virt -nographic \
		-bios $(DOCKER_OPENSBI) -kernel $(KERNEL_BIN)

clean:
	@$(MAKE) -C user clean
	@$(MAKE) -C os clean

.PHONY: all user kernel build run run-docker clean
