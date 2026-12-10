#!/bin/sh
set -eu

REPO_ROOT="$(cd "${SRCROOT}/.." && pwd)"
if command -v rustup >/dev/null 2>&1; then
  RUSTUP=rustup
elif [ -x /opt/homebrew/opt/rustup/bin/rustup ]; then
  RUSTUP=/opt/homebrew/opt/rustup/bin/rustup
else
  echo "error: rustup is required to build the iOS Rust library" >&2
  exit 1
fi

if [ "${PLATFORM_NAME}" = "iphonesimulator" ]; then
  # Xcode does not set CURRENT_ARCH for script phases.
  if [ "${ARCHS:-}" = "x86_64" ]; then
    RUST_TARGET=x86_64-apple-ios
  else
    RUST_TARGET=aarch64-apple-ios-sim
  fi
else
  RUST_TARGET=aarch64-apple-ios
fi

cd "${REPO_ROOT}"
RUST_COMPILER="$("${RUSTUP}" which rustc --toolchain 1.99.0)"
RUST_BIN="$(dirname "${RUST_COMPILER}")"
# Cargo does not invalidate cached objects when only the deployment target changes.
# Keep artifacts for each minimum iOS version separate, including C dependencies.
export IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:?Xcode must provide the minimum iOS version}"
export CARGO_TARGET_DIR="${REPO_ROOT}/target/ios-deployment-${IPHONEOS_DEPLOYMENT_TARGET}"
# Archives and other Release builds ship optimized Rust code.
if [ "${CONFIGURATION:-Debug}" = "Release" ]; then
  PROFILE=release
  set -- --release
else
  PROFILE=debug
  set --
fi
RUSTC="${RUST_COMPILER}" "${RUST_BIN}/cargo" build --locked --offline -p mlocraft-ios-bridge --target "${RUST_TARGET}" "$@"
mkdir -p "${DERIVED_FILE_DIR}"
cp "${CARGO_TARGET_DIR}/${RUST_TARGET}/${PROFILE}/libmlocraft_ios_bridge.a" "${DERIVED_FILE_DIR}/libmlocraft_ios_bridge.a"
