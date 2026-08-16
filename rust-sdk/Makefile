# Zinux Rust SDK — сборка демо-программы hello.zxe
#
# Требуется: rustup nightly (rust-src), qemu-system-i386, mtools (mcopy).
# Образ Zinux собирается из корня репозитория (make) и по умолчанию
# находится в ../zinux.img.

RUSTUP   ?= rustup run nightly
IMG      ?= ../zinux.img
JSON     = i686-zinux.json
NAME     = hello
ELF      = target/i686-zinux/release/$(NAME)
ZXE      = $(NAME).zxe
TOOL     = tools/zxe-pack/target/x86_64-unknown-linux-gnu/release/zxe-pack

.PHONY: all build packtool pack install run clean

all: build pack

# 1) Сборка no_std бинарника (build-std=core, линковка с 0x200030)
build:
	$(RUSTUP) cargo build --release -p $(NAME)

# 2) Утилита-упаковщик ELF -> .ZXE (собирается хостовым тулчейном)
packtool:
	cd tools/zxe-pack && $(RUSTUP) cargo build --release

# 3) Упаковка: заголовок 48 байт + машинный код
pack: build packtool
	$(TOOL) $(ELF) $(ZXE) $(NAME)

# 4) Копирование в FAT-образ Zinux (FAT16, offset 2048 секторов)
install: pack
	mcopy -i $(IMG)@@1048576 $(ZXE) ::/BIN/$(shell echo $(NAME) | tr a-z A-Z).zxe

# 5) Запуск в QEMU
run: install
	qemu-system-i386 -drive file=$(IMG),format=raw,index=0,media=disk -m 64 -vga std -accel tcg -machine pc,usb=off

clean:
	cargo clean
	rm -f $(ZXE)