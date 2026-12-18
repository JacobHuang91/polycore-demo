# Rust core. The Python and Node bindings are built by python/ and typescript/.
.PHONY: check fmt lint test

check: fmt lint test

fmt:
	cargo fmt --all --check

lint:
	cargo clippy --workspace --all-targets --locked -- -D warnings

test:
	cargo test --workspace --locked
