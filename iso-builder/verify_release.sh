#!/usr/bin/env bash
# Verify integrity and origin signature of a downloaded Molinux 7.0 release directory.
set -euo pipefail

DIR="${1:-.}"
cd "$DIR"

echo "=== 1. Verifying SHA-256 and SHA-512 checksums ==="
sha256sum -c SHA256SUMS
sha512sum -c SHA512SUMS

if [ -f SHA256SUMS.asc ]; then
    echo "=== 2. Verifying detached GPG signature ==="
    if [ -f molinux-release-pubkey.gpg.asc ]; then
        echo "(Importing bundled public key into temporary keyring — compare fingerprint with https://github.com/oypi/MoLinux)"
        TMP_GNUPG="$(mktemp -d)"
        trap 'rm -rf "$TMP_GNUPG"' EXIT
        GNUPGHOME="$TMP_GNUPG" gpg --batch --import molinux-release-pubkey.gpg.asc
        GNUPGHOME="$TMP_GNUPG" gpg --fingerprint
        GNUPGHOME="$TMP_GNUPG" gpg --verify SHA256SUMS.asc SHA256SUMS
        GNUPGHOME="$TMP_GNUPG" gpg --verify SHA512SUMS.asc SHA512SUMS
    else
        gpg --verify SHA256SUMS.asc SHA256SUMS
        gpg --verify SHA512SUMS.asc SHA512SUMS
    fi
fi

if [ -f SHA256SUMS.sig ] && [ -f allowed_signers ]; then
    echo "=== 3. Verifying OpenSSH signature ==="
    SIGNER_ID="$(awk '{print $1; exit}' allowed_signers)"
    ssh-keygen -Y verify -f allowed_signers -I "$SIGNER_ID" -n molinux-release -s SHA256SUMS.sig < SHA256SUMS
    ssh-keygen -Y verify -f allowed_signers -I "$SIGNER_ID" -n molinux-release -s SHA512SUMS.sig < SHA512SUMS
fi

echo "VERIFIED: Release hashes and available signatures match cleanly."
