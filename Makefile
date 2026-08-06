PREFIX ?= /usr
LIBDIR ?= $(PREFIX)/lib
PAM_MODULE_DIR ?= $(LIBDIR)/security
DESTDIR ?=

ROOT_DIR := $(dir $(realpath $(lastword $(MAKEFILE_LIST))))

all: check test build
.PHONY: all

dev: check test build-dev
.PHONY: dev

check: style lint
.PHONY: check

# test: test-default test-all
test: test-default
.PHONY: test

test-default:
	cargo test --all $(VERBOSE) -- $(ARGS)
.PHONY: test-default

test-all:
	cargo test --all --all-features $(VERBOSE) -- $(ARGS)
.PHONY: test-all

style:
	@rustup component add rustfmt --toolchain nightly 2> /dev/null
	cargo +nightly fmt --all -- --check $(VERBOSE)
.PHONY: style

lint:
	@rustup component add clippy --toolchain stable 2> /dev/null
	cargo +stable clippy --all-features --all --tests --examples -- -D clippy::all $(VERBOSE)
.PHONY: lint

format:
	@rustup component add rustfmt --toolchain nightly 2> /dev/null
	cargo +nightly fmt --all $(VERBOSE)
.PHONY: format

doc:
	cargo doc --workspace --all-features --no-deps $(VERBOSE)
.PHONY: doc

build: build-release
.PHONY: build

build-dev:
	cargo build --profile dev $(VERBOSE)
.PHONY: build-debug

build-release:
	cargo build --profile release $(VERBOSE)
.PHONY: build-release

install: build
	install -Dm755 target/release/libpam_network_filter.so \
		$(DESTDIR)$(PAM_MODULE_DIR)/pam_network_filter.so
.PHONY: install

uninstall:
	rm -f $(DESTDIR)$(PAM_MODULE_DIR)/pam_network_filter.so
.PHONY: uninstall

clean:
	cargo clean
	cmake --build $(ROOT_DIR)/tests/c/build --target clean
.PHONY: clean
