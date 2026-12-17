default: check

# Installs the application for the current user only, in ~/.local.
install-user:
    cargo build --profile fast --locked -p openstentor
    install -Dm755 "${CARGO_TARGET_DIR:-target}/fast/openstentor" ~/.local/bin/openstentor
    install -Dm644 assets/icons/io.github.baptgosse.OpenStentor.svg ~/.local/share/icons/hicolor/scalable/apps/io.github.baptgosse.OpenStentor.svg
    install -Dm644 assets/icons/io.github.baptgosse.OpenStentor-symbolic.svg ~/.local/share/icons/hicolor/symbolic/apps/io.github.baptgosse.OpenStentor-symbolic.svg
    install -Dm644 packaging/linux/io.github.baptgosse.OpenStentor.desktop ~/.local/share/applications/io.github.baptgosse.OpenStentor.desktop

# Installs for every user under /usr/local, with the udev rules and the freeze guard. Asks for your
# password, never changes a boot parameter.
install:
    cargo build --release --locked -p openstentor -p openstentor-device
    packaging/third-party-notices.py "${CARGO_TARGET_DIR:-target}/THIRD-PARTY-NOTICES.txt"
    sudo env NOTICES="${CARGO_TARGET_DIR:-target}/THIRD-PARTY-NOTICES.txt" UDEVDIR=/etc/udev/rules.d UNITDIR=/etc/systemd/system packaging/linux/stage.sh "${CARGO_TARGET_DIR:-target}/release/openstentor" / /usr/local
    sudo /usr/local/libexec/openstentor/openstentor-guard-reload

# Removes what `just install` installed. A guard that runs ends when its console is unplugged.
uninstall:
    sudo rm -f /etc/udev/rules.d/70-openstentor.rules /etc/udev/rules.d/71-openstentor-guard.rules
    sudo rm -f /etc/systemd/system/openstentor-guard@.service
    sudo rm -f /usr/local/libexec/openstentor/openstentor-guard /usr/local/libexec/openstentor/openstentor-guard-reload /usr/local/libexec/openstentor/openstentor-protect
    sudo rm -f /usr/local/bin/openstentor /usr/local/share/man/man1/openstentor.1
    sudo rm -f /usr/local/share/bash-completion/completions/openstentor /usr/local/share/zsh/site-functions/_openstentor /usr/local/share/fish/vendor_completions.d/openstentor.fish
    sudo rm -f /usr/local/share/applications/io.github.baptgosse.OpenStentor.desktop /usr/local/share/metainfo/io.github.baptgosse.OpenStentor.metainfo.xml
    sudo rm -f /usr/local/share/icons/hicolor/scalable/apps/io.github.baptgosse.OpenStentor.svg /usr/local/share/icons/hicolor/symbolic/apps/io.github.baptgosse.OpenStentor-symbolic.svg
    sudo rm -f /usr/local/share/licenses/openstentor/LICENSE /usr/local/share/licenses/openstentor/TRADEMARKS.md /usr/local/share/licenses/openstentor/THIRD-PARTY-NOTICES.txt
    sudo systemctl daemon-reload
    sudo udevadm control --reload

fmt:
    cargo fmt --all

lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings

# The tests read English texts: the computer must not ask for another language.
test:
    LC_ALL=C LANGUAGE= cargo test --workspace --all-targets --locked

# Finds every text of the sources and brings the template and each language up to date, keeping what is translated.
translations:
    python3 -B tools/translations.py update

# Says what is missing or wrong in the translations: placeholders, plural forms, out-of-date files.
translations-check:
    python3 -B tools/translations.py check

coverage:
    cargo llvm-cov --workspace --html --open

deny:
    cargo deny check

check: lint test
