#!/usr/bin/env bash
# Vercel build for filmcraft web (apps/filmcraft-web -> target/web/dist).
#
# `cargo xtask web` builds ONLY -p filmcraft-web for wasm32-unknown-unknown and
# runs wasm-bindgen 0.2.129, so the desktop/CLI crates are never built.
# xtask optionally runs wasm-opt -O2 with the feature flags needed by wasm-opt 108.
set -euo pipefail

export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export PATH="$HOME/.cargo/bin:$PATH"

log() { printf '\n==> %s\n' "$*"; }

# --- Rust toolchain --------------------------------------------------------
if ! command -v cargo >/dev/null 2>&1 || ! command -v rustup >/dev/null 2>&1; then
  log "installing rustup (stable + wasm32-unknown-unknown)"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --default-toolchain stable --target wasm32-unknown-unknown
else
  log "ensuring stable + wasm32-unknown-unknown"
  rustup toolchain install stable --target wasm32-unknown-unknown --profile minimal --no-self-update
  rustup default stable
fi
export PATH="$HOME/.cargo/bin:$PATH"
rustup target add wasm32-unknown-unknown
rustc --version
cargo --version

# --- wasm-bindgen CLI must match the crate exactly (0.2.129) ----------------
if ! command -v wasm-bindgen >/dev/null 2>&1 || ! wasm-bindgen --version 2>/dev/null | grep -q "0.2.129"; then
  log "installing wasm-bindgen-cli 0.2.129"
  cargo install wasm-bindgen-cli --version 0.2.129 --locked
fi
wasm-bindgen --version

# --- optional wasm-opt for xtask's optimizer step ---------------------------
# xtask already passes --enable-bulk-memory etc.; it only skips when wasm-opt
# is absent. Install binaryen only when asked (adds build time).
if [ "${INSTALL_WASM_OPT:-0}" = "1" ] && ! command -v wasm-opt >/dev/null 2>&1; then
  log "installing binaryen (wasm-opt)"
  npm install --silent -g binaryen
fi

# --- build (web crate only) -------------------------------------------------
# Vercel Hobby caps a build at 45 minutes. The workspace uses
# codegen-units=1 + thin LTO, which is too slow on the 2 vCPU builder for the
# full filmcraft-web graph. Parallelize codegen and skip LTO for the web build
# only; the wasm is slightly larger/slower, and this can be revisited with a
# Pro build machine. The override is exported here so `cargo xtask web` (and
# the cargo build it spawns) inherits it.
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS="${CARGO_PROFILE_RELEASE_CODEGEN_UNITS:-16}"
export CARGO_PROFILE_RELEASE_LTO="${CARGO_PROFILE_RELEASE_LTO:-false}"

log "cargo xtask web -> target/web/dist"
cargo xtask web

log "done:"
ls -la target/web/dist