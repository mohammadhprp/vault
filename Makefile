.PHONY: build run test format clean
build:
	cargo build --locked --release
	sh scripts/bundle.sh

run: build
	open dist/vault.app

test:
	blood test
	blood check
	blood lint
	cargo test --locked
	cargo fmt --check

format:
	cargo fmt

clean:
	cargo clean
	rm -rf dist/vault.app
