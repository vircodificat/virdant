.PHONY: build test clean install

PREFIX=${HOME}/.local/virdant

build:
	cargo build --release

test:
	cargo test

clean:
	cargo clean

install: build
	mkdir -p ${PREFIX}/bin
	exes=$(shell find target/release/ -maxdepth 1 -type f -perm -u+x)
	for exe in $$(find target/release/ -maxdepth 1 -type f -perm -u+x); do \
		echo $$exe; \
		cp $$exe $(PREFIX)/bin/; \
	done

