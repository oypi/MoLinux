#!/usr/bin/env bash
# Reproducible 64-bit native build of xmorph/libmorph + gtkmorph for Ubuntu 26.04 amd64.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
VENDOR_DIR="$(cd "$SCRIPT_DIR/../vendor" && pwd)"
SRC_DIR="${1:-${HOME}/src_ports/xmorph}"
STAGE_DIR="${2:-/tmp/xmorph_stage}"
BUILD_DIR="/tmp/xmorph_build_clean"

if [ ! -d "$SRC_DIR" ] && [ -f "$VENDOR_DIR/xmorph.tar.xz" ]; then
    rm -rf /tmp/vendor_xmorph_src && mkdir -p /tmp/vendor_xmorph_src
    tar -xf "$VENDOR_DIR/xmorph.tar.xz" -C /tmp/vendor_xmorph_src --strip-components=1
    SRC_DIR="/tmp/vendor_xmorph_src"
fi

rm -rf "$BUILD_DIR" "$STAGE_DIR"
cp -a "$SRC_DIR" "$BUILD_DIR"
cd "$BUILD_DIR"

for p in debian/patches/Fix-implicit-function-declaration.patch debian/patches/respect_LDFLAGS.diff; do
  [ -f "$p" ] && patch -p1 < "$p" || true
done

autoreconf -fi
CFLAGS="-O2 -std=gnu11 -fgnu89-inline -Wno-implicit-function-declaration -Wno-incompatible-pointer-types" \
CXXFLAGS="-O2" \
  ./configure --prefix=/usr --with-gtk=2 --without-tkmorph --without-waili

make -j"$(nproc)"
make DESTDIR="$STAGE_DIR" install

echo "Staged xmorph/gtkmorph binaries into $STAGE_DIR"
