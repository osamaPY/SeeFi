#!/bin/sh
# One-command installer for SeeFi (macOS & Linux).
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/pueo-labs/SeeFi/main/scripts/install.sh | sh
# Options:
#   SEEFI_INSTALL_DIR="$HOME/.local/bin"  Override destination directory for release binaries
#   SEEFI_FROM_SOURCE=1                   Skip release lookup and build from source via cargo

set -eu

REPO="pueo-labs/SeeFi"
BIN_NAME="seefi"
INSTALL_DIR="${SEEFI_INSTALL_DIR:-$HOME/.local/bin}"

say() {
    printf '%s\n' "$*"
}

err() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

detect_target() {
    os="$(uname -s)"
    arch="$(uname -m)"
    case "$os" in
        Linux) os_slug="linux" ;;
        Darwin) os_slug="macos" ;;
        *) err "unsupported OS '$os' (use scripts/install.ps1 on Windows)" ;;
    esac
    case "$arch" in
        x86_64 | amd64) arch_slug="x86_64" ;;
        arm64 | aarch64) arch_slug="aarch64" ;;
        *) err "unsupported CPU architecture '$arch'" ;;
    esac
    printf '%s-%s' "$os_slug" "$arch_slug"
}

verify_sha256() {
    file="$1"
    expected="$2"
    if command -v sha256sum >/dev/null 2>&1; then
        actual="$(sha256sum "$file" | awk '{print $1}')"
    elif command -v shasum >/dev/null 2>&1; then
        actual="$(shasum -a 256 "$file" | awk '{print $1}')"
    else
        err "neither sha256sum nor shasum found to verify release checksum"
    fi
    if [ "$actual" != "$expected" ]; then
        err "SHA-256 checksum mismatch for $file (expected $expected, got $actual)"
    fi
}

try_release_install() {
    target="$1"
    if ! command -v curl >/dev/null 2>&1 || ! command -v tar >/dev/null 2>&1; then
        return 1
    fi

    asset="${BIN_NAME}-${target}.tar.gz"
    base_url="https://github.com/${REPO}/releases/latest/download"
    tmp_dir="$(mktemp -d)"
    trap 'rm -rf "$tmp_dir"' EXIT INT TERM

    if ! curl -fsSL "${base_url}/${asset}" -o "${tmp_dir}/${asset}" 2>/dev/null; then
        rm -rf "$tmp_dir"
        trap - EXIT INT TERM
        return 1
    fi
    if ! curl -fsSL "${base_url}/${asset}.sha256" -o "${tmp_dir}/${asset}.sha256" 2>/dev/null; then
        rm -rf "$tmp_dir"
        trap - EXIT INT TERM
        return 1
    fi

    expected="$(awk '{print tolower($1)}' "${tmp_dir}/${asset}.sha256")"
    if [ -z "$expected" ] || [ "${#expected}" -ne 64 ]; then
        err "invalid SHA-256 checksum file for ${asset}"
    fi
    verify_sha256 "${tmp_dir}/${asset}" "$expected"

    mkdir -p "$INSTALL_DIR"
    tar -xzf "${tmp_dir}/${asset}" -C "$tmp_dir"
    if [ ! -f "${tmp_dir}/${BIN_NAME}" ]; then
        err "release archive missing '${BIN_NAME}' binary"
    fi
    chmod +x "${tmp_dir}/${BIN_NAME}"
    mv "${tmp_dir}/${BIN_NAME}" "${INSTALL_DIR}/${BIN_NAME}"

    if [ -f "${tmp_dir}/${BIN_NAME}-ui" ]; then
        chmod +x "${tmp_dir}/${BIN_NAME}-ui"
        mv "${tmp_dir}/${BIN_NAME}-ui" "${INSTALL_DIR}/${BIN_NAME}-ui"
    fi

    rm -rf "$tmp_dir"
    trap - EXIT INT TERM

    say "Installed ${BIN_NAME} (${target} release) to ${INSTALL_DIR}/${BIN_NAME}"
    case ":${PATH}:" in
        *":${INSTALL_DIR}:"*) ;;
        *) say "Note: add ${INSTALL_DIR} to your PATH, e.g.: export PATH=\"${INSTALL_DIR}:\$PATH\"" ;;
    esac
    return 0
}

install_from_source() {
    if ! command -v cargo >/dev/null 2>&1; then
        err "no prebuilt release found and 'cargo' is not installed. Install Rust (>= 1.85) from https://rustup.rs and re-run."
    fi
    say "Building ${BIN_NAME} (0 external crates) and ${BIN_NAME}-ui (winit + softbuffer) from source..."
    cargo install --git "https://github.com/${REPO}.git" --locked --force seefi-cli seefi-ui
}

main() {
    target="$(detect_target)"
    if [ "${SEEFI_FROM_SOURCE:-0}" != "1" ]; then
        if try_release_install "$target"; then
            "${INSTALL_DIR}/${BIN_NAME}" --version || true
            say "Try: ${BIN_NAME} verify"
            exit 0
        fi
        say "No prebuilt release found for ${target}; falling back to pure-Rust cargo source install."
    fi

    install_from_source
    if command -v "$BIN_NAME" >/dev/null 2>&1; then
        "$BIN_NAME" --version
        say "Try: ${BIN_NAME} verify"
    else
        say "Installed via cargo. Ensure \$HOME/.cargo/bin is in your PATH, then run: ${BIN_NAME} verify"
    fi
}

main "$@"
