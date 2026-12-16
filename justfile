default: check

# Installs the application for the current user only, in ~/.local.
install-user:
    cargo build --profile fast --locked -p opencaster
    install -Dm755 "${CARGO_TARGET_DIR:-target}/fast/opencaster" ~/.local/bin/opencaster
    install -Dm644 assets/icons/io.github.baptgosse.OpenCaster.svg ~/.local/share/icons/hicolor/scalable/apps/io.github.baptgosse.OpenCaster.svg
    install -Dm644 assets/icons/io.github.baptgosse.OpenCaster-symbolic.svg ~/.local/share/icons/hicolor/symbolic/apps/io.github.baptgosse.OpenCaster-symbolic.svg
    install -Dm644 packaging/linux/io.github.baptgosse.OpenCaster.desktop ~/.local/share/applications/io.github.baptgosse.OpenCaster.desktop

# Installs for every user under /usr/local, with the udev rules and the freeze guard. Asks for your
# password, never changes a boot parameter.
install:
    cargo build --release --locked -p opencaster -p opencaster-device
    sudo env UDEVDIR=/etc/udev/rules.d UNITDIR=/etc/systemd/system packaging/linux/stage.sh "${CARGO_TARGET_DIR:-target}/release/opencaster" / /usr/local
    sudo /usr/local/libexec/opencaster/opencaster-guard-reload

# Removes what `just install` installed. A guard that runs ends when its console is unplugged.
uninstall:
    sudo rm -f /etc/udev/rules.d/70-opencaster.rules /etc/udev/rules.d/71-opencaster-guard.rules
    sudo rm -f /etc/systemd/system/opencaster-guard@.service
    sudo rm -f /usr/local/libexec/opencaster/opencaster-guard /usr/local/libexec/opencaster/opencaster-guard-reload /usr/local/libexec/opencaster/opencaster-protect
    sudo rm -f /usr/local/bin/opencaster /usr/local/share/man/man1/opencaster.1
    sudo rm -f /usr/local/share/bash-completion/completions/opencaster /usr/local/share/zsh/site-functions/_opencaster /usr/local/share/fish/vendor_completions.d/opencaster.fish
    sudo rm -f /usr/local/share/applications/io.github.baptgosse.OpenCaster.desktop /usr/local/share/metainfo/io.github.baptgosse.OpenCaster.metainfo.xml
    sudo rm -f /usr/local/share/icons/hicolor/scalable/apps/io.github.baptgosse.OpenCaster.svg /usr/local/share/icons/hicolor/symbolic/apps/io.github.baptgosse.OpenCaster-symbolic.svg
    sudo rm -f /usr/local/share/licenses/opencaster/LICENSE /usr/local/share/licenses/opencaster/TRADEMARKS.md
    sudo systemctl daemon-reload
    sudo udevadm control --reload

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
