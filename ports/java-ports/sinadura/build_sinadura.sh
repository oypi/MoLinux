#!/usr/bin/env bash
# Extract legacy Sinadura 2.1.0 IzPack installer cleanly for Ubuntu 26.04 amd64 (OpenJDK 21 + SWT4).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ORIG_JAR="${1:-/home/oneypi/molinux_orig/rootfs/usr/share/sinadura/sinaduraDesktop-2.1.0-standard.jar}"
STAGE_DIR="${2:-/tmp/sinadura_stage}"
TARGET_SHARE="$STAGE_DIR/usr/share/sinadura"
WORK_DIR="/tmp/sinadura_unpack_build"

if [ ! -f "$ORIG_JAR" ]; then
    echo "Missing Sinadura installer JAR: $ORIG_JAR" >&2
    exit 1
fi

rm -rf "$WORK_DIR" "$STAGE_DIR"
mkdir -p "$WORK_DIR" "$TARGET_SHARE" "$STAGE_DIR/usr/bin"

unzip -q -o "$ORIG_JAR" packs/pack-sinadura -d "$WORK_DIR"
javac -cp "$ORIG_JAR" "$SCRIPT_DIR/UnpackSinadura.java" -d "$WORK_DIR"
java -cp "$WORK_DIR:$ORIG_JAR" UnpackSinadura "$WORK_DIR/packs/pack-sinadura" "$TARGET_SHARE"

# Strip x86-32 SWT and IzPack installer JARs; runtime uses system amd64 libswt-gtk-4-java
rm -f "$TARGET_SHARE/lib/"x86-*.jar "$TARGET_SHARE/lib/"izpack-*.jar

# Overlay modernized hardware-preferences.csv (opensc-pkcs11.so for DNIe / FNMT cards)
install -Dm644 "$SCRIPT_DIR/resources/preferences/hardware-preferences.csv" \
    "$TARGET_SHARE/resources/preferences/hardware-preferences.csv"

# Install modernized OpenJDK 21 launchers
install -Dm755 "$SCRIPT_DIR/bin/sinadura-gui" "$STAGE_DIR/usr/bin/sinadura-gui"
install -Dm755 "$SCRIPT_DIR/bin/sinadura-console" "$STAGE_DIR/usr/bin/sinadura-console"

echo "Staged Sinadura 2.1.0 amd64 runtime into $STAGE_DIR"
