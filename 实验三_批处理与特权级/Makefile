export RUSTC_BOOTSTRAP := 1

QEMU := qemu-system-riscv64
OPENSBI := /usr/local/share/qemu/opensbi-riscv64-generic-fw_dynamic.bin
KERNEL_BIN := os/target/riscv64gc-unknown-none-elf/release/os.bin
DOCKER_IMAGE ?= myopeneuler
HOST_DIR ?= $(CURDIR)

all: build

user:
	@$(MAKE) -C user build

kernel: user
	@$(MAKE) -C os build

build: kernel

run:
	@$(QEMU) \
		-machine virt \
		-nographic \
		-bios $(OPENSBI) \
		-kernel $(KERNEL_BIN)

run-docker:
	@docker run --rm -v "$(HOST_DIR):/workspace" -w /workspace $(DOCKER_IMAGE) \
		$(QEMU) -machine virt -nographic \
		-bios $(OPENSBI) -kernel $(KERNEL_BIN)

clean:
	@$(MAKE) -C user clean
	@$(MAKE) -C os clean

.PHONY: all user kernel build run run-docker clean
