# Gamepad - gamepad / joystick tester
# Task runner (https://github.com/casey/just). `make <task>` forwards here.

default:
    @just --list

# ==============================================================================
# Development
# ==============================================================================

# Run the app (debug). Extra args are passed through.
dev *args="":
    cargo run -- {{args}}

# Run the app with debug logs
dev-log:
    RUST_LOG=gamepad=debug,gamepad_infra=debug,warn cargo run

# Run the app optimised (performance checks)
dev-release:
    cargo run --release

# Export the controller drawings of every layout as SVG into target/geometry-preview/
preview-geometry:
    GAMEPAD_PREVIEW_DIR="$PWD/target/geometry-preview" cargo test -q -p gamepad-core export_svg_previews_when_requested
    @echo "SVGs in target/geometry-preview/"

# ==============================================================================
# Quality
# ==============================================================================

# Type-check the workspace
check:
    cargo check --workspace --all-targets

# Fast tests: pure crates only (no gpui build)
test-core:
    cargo test -q -p gamepad-core -p gamepad-i18n -p gamepad-theme

# All tests
test:
    cargo test --workspace

# Formatting, clippy (-D warnings) and project rule scripts
lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    python3 scripts/check_architecture.py
    python3 scripts/check_conventions.py
    python3 scripts/check_traceability.py --strict

# Format the code
format:
    cargo fmt --all

# The quality gate: must pass before a task is done
verify: lint test

# ==============================================================================
# Build & distribution
# ==============================================================================

# Release binary into dist/linux/
build-linux:
    cargo build --release
    @mkdir -p dist/linux
    @cp -f target/release/gamepad dist/linux/
    @echo "Linux build: dist/linux/gamepad"

# Cross-compile Windows binary into dist/windows/ (x86_64-pc-windows-gnu)
build-windows:
    cargo build --release --target x86_64-pc-windows-gnu
    @mkdir -p dist/windows
    @cp -f target/x86_64-pc-windows-gnu/release/gamepad.exe dist/windows/
    @echo "Windows build: dist/windows/gamepad.exe"

# Release binary and Gamepad.app bundle (requires a macOS host)
build-macos:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "$(uname -s)" != "Darwin" ]; then echo "macOS builds require a macOS host." >&2; exit 1; fi
    cargo build --release
    APP=dist/macos/Gamepad.app
    mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
    cp -f target/release/gamepad "$APP/Contents/MacOS/"
    VERSION=$(just version)
    sed "s/VERSION_PLACEHOLDER/${VERSION}/g" packaging/macos/Info.plist > "$APP/Contents/Info.plist"
    echo -n "APPL????" > "$APP/Contents/PkgInfo"
    cp -f packaging/macos/assets/gamepad.icns "$APP/Contents/Resources/" 2>/dev/null || true
    echo "macOS build: $APP"

# Alias for build-macos
build-mac: build-macos

# Default release build for the host
build: build-linux

# Generate icon assets from assets/gamepad.svg (all, linux, macos, windows)
icons target="all":
    ./packaging/scripts/generate-icons.sh --{{target}}

# Remove build artifacts
clean:
    rm -rf dist
    cargo clean

# Show the version, or set it everywhere: just version 1.2.3
version new_version="":
    #!/usr/bin/env bash
    set -euo pipefail
    NEW_V="{{new_version}}"; NEW_V="${NEW_V#v}"
    if [ -z "$NEW_V" ]; then
        awk '/^\[workspace.package\]/ {p=1} p && /^version =/ {gsub(/"/, "", $3); print $3; exit}' Cargo.toml
        exit 0
    fi
    awk -v v="$NEW_V" '/^\[workspace.package\]/ {p=1} p && /^version =/ {sub(/".*"/, "\"" v "\""); p=0} 1' Cargo.toml > Cargo.toml.tmp && mv Cargo.toml.tmp Cargo.toml
    sed -i.bak -E 's/(!define VERSION ")[^"]*(")/\1'"$NEW_V"'\2/' packaging/windows/gamepad.nsi && rm -f packaging/windows/gamepad.nsi.bak
    sed -i.bak -E 's/"tag_name": "v[^"]*"/"tag_name": "v'"$NEW_V"'"/' .mock/event.json && rm -f .mock/event.json.bak
    cargo check --quiet
    echo "Version set to $NEW_V"

# ==============================================================================
# Release automation (local, via act)
# ==============================================================================

# Run release workflows locally with act (linux, windows, macos or empty for linux+windows)
release target="":
    #!/usr/bin/env bash
    set -euo pipefail
    command -v act >/dev/null || { echo "Error: 'act' is not installed."; exit 1; }
    mkdir -p dist
    case "{{target}}" in
      "") act release -e .mock/event.json --artifact-server-path ./dist \
            -W .github/workflows/release-linux.yml -W .github/workflows/release-windows.yml \
            -P windows-latest=catthehacker/ubuntu:act-latest -P ubuntu-24.04-arm=catthehacker/ubuntu:act-latest ;;
      linux) act release -e .mock/event.json --artifact-server-path ./dist -W .github/workflows/release-linux.yml \
            -P ubuntu-24.04-arm=catthehacker/ubuntu:act-latest ;;
      windows) act release -e .mock/event.json --artifact-server-path ./dist -W .github/workflows/release-windows.yml \
            -P windows-latest=catthehacker/ubuntu:act-latest ;;
      mac|macos) echo "act cannot emulate macOS runners; trying anyway."; \
            act release -e .mock/event.json --artifact-server-path ./dist -W .github/workflows/release-macos.yml || true ;;
      *) echo "Unknown target '{{target}}' (linux, windows, macos)"; exit 1 ;;
    esac
