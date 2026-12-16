default: check

fmt:
    cargo fmt --all

lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings

test:
    cargo test --workspace --all-targets --locked

coverage:
    cargo llvm-cov --workspace --html --open

deny:
    cargo deny check

check: lint test
