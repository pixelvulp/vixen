CC ?= cc
CFLAGS ?= -O2 -Wall -Wextra -std=c11
CARGO ?= cargo
PREFIX ?= $(HOME)/.local

RUST_BIN := rust/target/release/vixen

all: vixen

# Rust implementation (primary). The binary embeds vixen.vix and stdlib.vix
# at compile time via include_str!, so no code generation step is needed.
vixen: $(RUST_BIN)
	ln -sf $(RUST_BIN) vixen

$(RUST_BIN): rust/Cargo.toml $(wildcard rust/src/*.rs) vixen.vix stdlib.vix
	$(CARGO) build --release --manifest-path rust/Cargo.toml

# C implementation (reference). Kept for comparison and fallback.
vixen-c: vixen.c vixen.vix stdlib.vix tools/mkrom.sh
	tools/mkrom.sh vixen.vix stdlib.vix vixen_vix.h
	$(CC) $(CFLAGS) -DVIXEN_VIX_EMBEDDED -o vixen-c vixen.c -lm

install: vixen
	install -Dm755 $(RUST_BIN) $(PREFIX)/bin/vixen

test: vixen
	./tests/run.sh

selfhost: vixen
	./vixen tests/all.vix
	./vixen vixen.vix -e 'print("two layers", 40 + 2)'
	@echo "self-hosted: all tests passed"

# C reference targets
test-c: vixen-c
	VIXEN_C=1 ./tests/run.sh

selfhost-c: vixen-c
	./vixen-c tests/all.vix
	./vixen-c vixen.vix -e 'print("two layers", 40 + 2)'
	@echo "self-hosted (C): all tests passed"

clean:
	rm -f vixen vixen-c vixen_vix.h
	$(CARGO) clean --manifest-path rust/Cargo.toml

.PHONY: all install test selfhost test-c selfhost-c clean
