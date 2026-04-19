KERNEL := target/aarch64-unknown-none/debug/kernel
MAKEFILE_DIR := $(patsubst %/,%,$(dir $(abspath $(lastword $(MAKEFILE_LIST)))))

.PHONY: all run clean build-limine

all: $(KERNEL)

$(KERNEL):
	cargo build

run: $(KERNEL)
	qemu-system-aarch64 \
		-machine virt \
		-cpu cortex-a57 \
		-m 256M \
		-nographic \
		-kernel $(KERNEL)

clean:
	cargo clean
