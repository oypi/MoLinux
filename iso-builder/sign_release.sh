#!/usr/bin/env bash
# Generate verifiable SHA256/SHA512 checksums, build provenance metadata, and
# detached cryptographic signatures (GPG and/or SSH) for Molinux 7.0 releases.
set -euo pipefail

ISO_PATH="${1:-${HOME}/Molinux_7.0_Cervantes_Edu_amd64.iso}"
DEBS_DIR="${2:-/tmp/molinux_debs}"
OUT_DIR="${3:-$(dirname "$ISO_PATH")/release_artifacts}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

[ -f "$ISO_PATH" ] || { echo "Missing ISO: $ISO_PATH" >&2; exit 1; }
mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"

ISO_NAME="$(basename "$ISO_PATH")"
ISO_ABS="$(cd "$(dirname "$ISO_PATH")" && pwd)/$ISO_NAME"
if [ ! "$ISO_ABS" -ef "$OUT_DIR/$ISO_NAME" ]; then
    ln -f "$ISO_ABS" "$OUT_DIR/$ISO_NAME" 2>/dev/null || cp -f "$ISO_ABS" "$OUT_DIR/$ISO_NAME"
fi

if [ -d "$DEBS_DIR" ]; then
    (cd "$DEBS_DIR" && sha256sum *.deb > "$OUT_DIR/molinux_debs.sha256")
fi

# Capture full installed package manifest from squashfs/rootfs if present
ROOTFS_MANIFEST="${BUILD_ROOT:-${HOME}/molinux_2026_iso}/rootfs"
if [ -d "$ROOTFS_MANIFEST/var/lib/dpkg" ]; then
    dpkg-query --admindir="$ROOTFS_MANIFEST/var/lib/dpkg" -W -f='${Package}\t${Version}\t${Architecture}\n' \
        | LC_ALL=C sort > "$OUT_DIR/filesystem.manifest"
fi

# Deterministic multi-algorithm checksums over ISO + manifests + deb hashes
(
    cd "$OUT_DIR"
    TARGETS=("$ISO_NAME")
    [ -f molinux_debs.sha256 ] && TARGETS+=("molinux_debs.sha256")
    [ -f filesystem.manifest ] && TARGETS+=("filesystem.manifest")
    sha256sum "${TARGETS[@]}" > SHA256SUMS
    sha512sum "${TARGETS[@]}" > SHA512SUMS
)

GIT_REV="$(git -c safe.directory="$REPO_ROOT" -C "$REPO_ROOT" rev-parse --verify HEAD 2>/dev/null || echo 'UNCOMMITTED')"
GIT_DIRTY="$(git -c safe.directory="$REPO_ROOT" -C "$REPO_ROOT" status --porcelain --untracked-files=no 2>/dev/null | wc -l | tr -d ' ' || true)"
ISO_SHA256="$(awk -v f="$ISO_NAME" '$2==f {print $1}' "$OUT_DIR/SHA256SUMS")"
ISO_SHA512="$(awk -v f="$ISO_NAME" '$2==f {print $1}' "$OUT_DIR/SHA512SUMS")"
ISO_BYTES="$(stat -c%s "$OUT_DIR/$ISO_NAME")"

MOL_GIT_REV="$GIT_REV" MOL_GIT_DIRTY="$GIT_DIRTY" MOL_ISO_NAME="$ISO_NAME" \
MOL_ISO_BYTES="$ISO_BYTES" MOL_ISO_SHA256="$ISO_SHA256" MOL_ISO_SHA512="$ISO_SHA512" \
MOL_OUT_DIR="$OUT_DIR" python3 - <<'PY'
import json
import os
from datetime import datetime, timezone
from pathlib import Path

out = {
    "project": "Molinux 7.0 Cervantes",
    "repository": "https://github.com/oypi/MoLinux",
    "maintainer": "oneypi (oypi)",
    "license": "GPL-3.0-or-later",
    "git_commit": os.environ["MOL_GIT_REV"].strip(),
    "git_dirty_tracked_files": int(os.environ["MOL_GIT_DIRTY"] or "0"),
    "built_utc": datetime.now(timezone.utc).isoformat(),
    "artifact": {
        "filename": os.environ["MOL_ISO_NAME"],
        "size_bytes": int(os.environ["MOL_ISO_BYTES"]),
        "sha256": os.environ["MOL_ISO_SHA256"],
        "sha512": os.environ["MOL_ISO_SHA512"],
    },
}
Path(os.environ["MOL_OUT_DIR"], "BUILD_PROVENANCE.json").write_text(
    json.dumps(out, indent=2) + "\n", encoding="utf-8"
)
PY

# Append provenance JSON digest into checksum files
(
    cd "$OUT_DIR"
    sha256sum BUILD_PROVENANCE.json >> SHA256SUMS
    sha512sum BUILD_PROVENANCE.json >> SHA512SUMS
)

# Sign SHA256SUMS & SHA512SUMS if GPG secret key or SSH signing key is configured
SIGNED_HOW=()
if command -v gpg >/dev/null 2>&1 && [ -n "$(gpg --list-secret-keys --with-colons 2>/dev/null | grep '^sec')" ]; then
    GPG_KEY="${GPG_KEY_ID:-}"
    GPG_ARGS=(--batch --yes --armor --detach-sign)
    [ -n "$GPG_KEY" ] && GPG_ARGS+=(-u "$GPG_KEY")
    gpg "${GPG_ARGS[@]}" -o "$OUT_DIR/SHA256SUMS.asc" "$OUT_DIR/SHA256SUMS"
    gpg "${GPG_ARGS[@]}" -o "$OUT_DIR/SHA512SUMS.asc" "$OUT_DIR/SHA512SUMS"
    gpg --armor --export "${GPG_KEY:-}" > "$OUT_DIR/molinux-release-pubkey.gpg.asc" || true
    SIGNED_HOW+=("gpg")
fi

SSH_KEY="${SSH_SIGNING_KEY:-$HOME/.ssh/id_ed25519}"
if command -v ssh-keygen >/dev/null 2>&1 && [ -f "$SSH_KEY" ]; then
    ssh-keygen -Y sign -f "$SSH_KEY" -n molinux-release "$OUT_DIR/SHA256SUMS"
    ssh-keygen -Y sign -f "$SSH_KEY" -n molinux-release "$OUT_DIR/SHA512SUMS"
    if [ -f "${SSH_KEY}.pub" ]; then
        printf 'oypi@github namespaces="molinux-release" %s\n' "$(cat "${SSH_KEY}.pub")" > "$OUT_DIR/allowed_signers"
    fi
    SIGNED_HOW+=("ssh")
fi

echo "=== Release Verification Bundle Ready in $OUT_DIR ==="
cat "$OUT_DIR/SHA256SUMS"
echo "Signed methods: ${SIGNED_HOW[*]:-none (checksums + provenance ready; provide GPG_KEY_ID or SSH_SIGNING_KEY to detach-sign)}"
