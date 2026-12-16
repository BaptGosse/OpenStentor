default: check

# Installs the application for the current user only, in ~/.local.
install-user:
    cargo build --profile fast --locked -p opencaster
    install -Dm755 "${CARGO_TARGET_DIR:-target}/fast/opencaster" ~/.local/bin/opencaster
    install -Dm644 assets/icons/io.github.baptgosse.OpenCaster.svg ~/.local/share/icons/hicolor/scalable/apps/io.github.baptgosse.OpenCaster.svg
    install -Dm644 assets/icons/io.github.baptgosse.OpenCaster-symbolic.svg ~/.local/share/icons/hicolor/symbolic/apps/io.github.baptgosse.OpenCaster-symbolic.svg
    install -Dm644 packaging/linux/io.github.baptgosse.OpenCaster.desktop ~/.local/share/applications/io.github.baptgosse.OpenCaster.desktop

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
