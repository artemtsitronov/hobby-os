KERNEL := target/x86_64-unknown-none/debug/hobby-os
LIMINE := /usr/share/limine/BOOTX64.EFI
OVMF   := /usr/share/edk2/x64/OVMF_CODE.4m.fd

.PHONY: build run clean

build:
	cargo build
	mkdir -p iso/EFI/BOOT iso/boot/limine
	cp $(LIMINE) iso/EFI/BOOT/
	cp limine.conf iso/boot/limine/
	cp $(KERNEL) iso/boot/kernel

run: build
	qemu-system-x86_64 -machine q35 -m 256M \
		-drive if=pflash,format=raw,readonly=on,file=$(OVMF) \
		-drive format=raw,file=fat:rw:iso \
		-serial file:serial.log

clean:
	cargo clean
	rm -rf iso serial.log
