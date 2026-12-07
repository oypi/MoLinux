#!/usr/bin/env bash
# Reproducible Ubuntu 26.04 LTS (resolute) amd64 Live + Installable ISO builder
# for Molinux 7.0 «Cervantes» (GNOME 50 + GDM3 + Popular Repos + Fleet & Lab Tools).
set -euo pipefail

if [ "$(id -u)" -ne 0 ]; then
    exec sudo DEBS_DIR="${DEBS_DIR:-/tmp/molinux_debs}" BUILD_ROOT="${BUILD_ROOT:-${HOME}/molinux_2026_iso}" CLEAN_ROOTFS="${CLEAN_ROOTFS:-0}" bash "$0" "$@"
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
DEBS_DIR="${DEBS_DIR:-/tmp/molinux_debs}"
BUILD_ROOT="${BUILD_ROOT:-${HOME}/molinux_2026_iso}"
ROOTFS="$BUILD_ROOT/rootfs"
IMAGE="$BUILD_ROOT/image"
ISO_OUT="${1:-${BUILD_ROOT}/Molinux_7.0_Cervantes_Edu_amd64.iso}"

cleanup() {
    set +e
    for m in "$ROOTFS/sys/firmware/efi/efivars" "$ROOTFS/dev/pts" "$ROOTFS/dev" "$ROOTFS/proc" "$ROOTFS/sys"; do
        mountpoint -q "$m" && umount -lf "$m"
    done
}
trap cleanup EXIT

echo "=== 0. Checking built Molinux .deb packages in $DEBS_DIR ==="
ls -lh "$DEBS_DIR"/*.deb >/dev/null

mkdir -p "$BUILD_ROOT"
if [ "${CLEAN_ROOTFS:-0}" = "1" ] || [ ! -f "$ROOTFS/etc/debian_version" ]; then
    rm -rf "$ROOTFS"
    mkdir -p "$ROOTFS"
    echo "=== 1. Bootstrapping clean Ubuntu 26.04 LTS (resolute) amd64 base ==="
    debootstrap --arch=amd64 --variant=minbase resolute "$ROOTFS" http://archive.ubuntu.com/ubuntu
fi

mkdir -p "$IMAGE/casper" "$IMAGE/boot/grub" "$IMAGE/preseed" "$IMAGE/.disk"

echo "=== 2. Mounting virtual filesystems & configuring popular repositories ==="
mount --bind /dev "$ROOTFS/dev"
mount --bind /dev/pts "$ROOTFS/dev/pts"
mount -t proc proc "$ROOTFS/proc"
mount -t sysfs sysfs "$ROOTFS/sys"
[ -d /sys/firmware/efi/efivars ] && mount --bind /sys/firmware/efi/efivars "$ROOTFS/sys/firmware/efi/efivars" || true

cp -L /etc/resolv.conf "$ROOTFS/etc/resolv.conf"
cat > "$ROOTFS/usr/sbin/policy-rc.d" <<'EOF'
#!/bin/sh
exit 101
EOF
chmod 0755 "$ROOTFS/usr/sbin/policy-rc.d"

rm -f "$ROOTFS/etc/apt/sources.list"
cat > "$ROOTFS/etc/apt/sources.list.d/ubuntu.sources" <<'EOF'
Types: deb
URIs: http://archive.ubuntu.com/ubuntu/
Suites: resolute resolute-updates resolute-backports
Components: main restricted universe multiverse
Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg

Types: deb
URIs: http://security.ubuntu.com/ubuntu/
Suites: resolute-security
Components: main restricted universe multiverse
Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg
EOF

chroot "$ROOTFS" /usr/bin/env DEBIAN_FRONTEND=noninteractive bash -euo pipefail -c '
rm -f /etc/apt/sources.list.d/mozilla.list
apt-get update
apt-get install -y --no-install-recommends ca-certificates curl gpg
'

# Mozilla Official APT repo (Real native Firefox .deb, zero Snap)
mkdir -p "$ROOTFS/etc/apt/keyrings" "$ROOTFS/etc/apt/sources.list.d" "$ROOTFS/etc/apt/preferences.d"
curl -fsSL https://packages.mozilla.org/apt/repo-signing-key.gpg -o "$ROOTFS/etc/apt/keyrings/packages.mozilla.org.asc"
cat > "$ROOTFS/etc/apt/sources.list.d/mozilla.list" <<'EOF'
deb [signed-by=/etc/apt/keyrings/packages.mozilla.org.asc] https://packages.mozilla.org/apt mozilla main
EOF
cat > "$ROOTFS/etc/apt/preferences.d/mozilla" <<'EOF'
Package: firefox*
Pin: origin packages.mozilla.org
Pin-Priority: 1001
EOF

echo "=== 3. Installing Kernel, GNOME 50, GDM3, Flathub, Fleet Admin & STEM Edu Suite ==="
chroot "$ROOTFS" /usr/bin/env DEBIAN_FRONTEND=noninteractive bash -euo pipefail -c '
dpkg --configure -a || true
apt-get update
apt-get install -y --no-install-recommends \
    linux-generic casper localechooser-data systemd-sysv sudo \
    network-manager iproute2 iw wpasupplicant \
    locales language-pack-es language-pack-gnome-es keyboard-configuration console-setup \
    xserver-xorg xwayland dbus-user-session x11-xserver-utils mesa-utils zstd \
    gnome-shell gdm3 gnome-session ubuntu-session ubuntu-settings gnome-shell-ubuntu-extensions \
    gnome-control-center gnome-tweaks nautilus ptyxis gnome-text-editor loupe papers \
    gnome-calculator gnome-disk-utility gnome-menus at-spi2-core libatk-adaptor zenity xdg-utils desktop-file-utils \
    xdg-desktop-portal-gnome xdg-desktop-portal-gtk xdg-terminal-exec \
    xdg-user-dirs xdg-user-dirs-gtk gvfs gvfs-backends gnome-keyring libpam-gnome-keyring policykit-desktop-privileges \
    gnome-software gnome-software-plugin-flatpak flatpak \
    yaru-theme-gnome-shell yaru-theme-gtk yaru-theme-icon yaru-theme-sound papirus-icon-theme \
    fonts-ubuntu fonts-inter-variable fonts-noto-color-emoji plymouth plymouth-themes \
    grub-pc-bin grub-efi-amd64-bin grub2-common efibootmgr os-prober \
    squashfs-tools rsync dosfstools btrfs-progs cryptsetup cryptsetup-initramfs \
    firefox firefox-l10n-es-es libreoffice-writer libreoffice-calc libreoffice-impress libreoffice-math libreoffice-draw libreoffice-l10n-es \
    gimp inkscape krita kdenlive scribus blender librecad sweethome3d \
    thonny geany fritzing arduino kicad simulide logisim tkgate openscad qelectrotech \
    step kalzium avogadro bkchem wxmaxima octave kgeography calibre \
    audacity musescore3 lmms vlc tuxpaint tuxmath geogebra \
    openboard gcompris-qt vokoscreen-ng pdfarranger stellarium fastfetch \
    ansible nmap arp-scan macchanger partclone openssh-server chrony ipcalc \
    calamares nftables ufw apparmor-utils firejail clamav unattended-upgrades opensc-pkcs11 pcscd \
    libgtk-4-1 libadwaita-1-0 libwebkitgtk-6.0-4 gstreamer1.0-plugins-good gstreamer1.0-libav \
    openjdk-21-jre libswt-gtk-4-java libswt-cairo-gtk-4-jni \
    libgtk2.0-0t64 libfftw3-double3 guile-3.0-libs python3-gi gir1.2-gtk-4.0 gir1.2-adw-1

# Register popular Flathub repository cleanly into Flatpak / GNOME Software
flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo || true
'

echo "=== 4. Installing all 9 Molinux 7.0 .deb packages ==="
mkdir -p "$ROOTFS/var/cache/molinux-debs"
cp -f "$DEBS_DIR"/*.deb "$ROOTFS/var/cache/molinux-debs/"
chroot "$ROOTFS" /usr/bin/env DEBIAN_FRONTEND=noninteractive bash -euo pipefail -c '
apt-get install -y --reinstall --allow-downgrades /var/cache/molinux-debs/*.deb
rm -rf /var/cache/molinux-debs
'

echo "=== 5. Configuring Spanish locale, casper live user, GDM3 autologin & rescue trigger ==="
cat > "$ROOTFS/etc/casper.conf" <<'EOF'
export USERNAME="molinux"
export USERFULLNAME="Usuario Molinux"
export HOST="molinux"
export BUILD_SYSTEM="Ubuntu"
export FLAVOUR="Molinux"
EOF

# Casper-bottom script to expose Instalar Molinux desktop icon in live session & ensure clean autologin
mkdir -p "$ROOTFS/usr/share/initramfs-tools/scripts/casper-bottom"
cat > "$ROOTFS/usr/share/initramfs-tools/scripts/casper-bottom/99molinux_live" <<'EOF'
#!/bin/sh
PREREQ=""
prereqs() { echo "$PREREQ"; }
case "$1" in prereqs) prereqs; exit 0;; esac

. /scripts/casper-functions
LIVE_USER="${USERNAME:-molinux}"
mkdir -p /root/home/${LIVE_USER}/Escritorio
for src_desk in /root/usr/share/applications/install-molinux.desktop /root/usr/share/applications/educamosclm-portal.desktop /root/usr/share/applications/guia-estudiante-molinux.desktop; do
    if [ -f "$src_desk" ]; then
        cp -f "$src_desk" "/root/home/${LIVE_USER}/Escritorio/$(basename "$src_desk")"
        chmod 0755 "/root/home/${LIVE_USER}/Escritorio/$(basename "$src_desk")"
    fi
done
chown -R 1000:1000 /root/home/${LIVE_USER}/Escritorio 2>/dev/null || true
if [ -x /root/usr/bin/dbus-run-session ] && [ -x /root/usr/bin/gio ]; then
    for d in /root/home/${LIVE_USER}/Escritorio/*.desktop; do
        [ -f "$d" ] && chroot /root sudo -i -u "${LIVE_USER}" dbus-run-session -- gio set "/home/${LIVE_USER}/Escritorio/$(basename "$d")" metadata::trusted true 2>/dev/null || true
    done
fi

# Ensure GDM3 live session autologin lands directly into modern GNOME desktop
if [ -f /root/etc/gdm3/custom.conf ]; then
    sed -i 's/^[# ]*AutomaticLoginEnable.*/AutomaticLoginEnable=true/; s/^[# ]*AutomaticLogin[[:space:]]*=.*/AutomaticLogin='"${USERNAME:-molinux}"'/' /root/etc/gdm3/custom.conf
    grep -q '^AutomaticLoginEnable=' /root/etc/gdm3/custom.conf || sed -i '/^\[daemon\]/a AutomaticLoginEnable=true\nAutomaticLogin='"${USERNAME:-molinux}" /root/etc/gdm3/custom.conf
fi

# Live-session only: permit passwordless Calamares launch for casper live user without exposing installed systems
mkdir -p /root/etc/polkit-1/rules.d
cat > /root/etc/polkit-1/rules.d/49-molinux-live-calamares.rules <<POLKIT_EOF
polkit.addRule(function(action, subject) {
    if (action.id == "com.github.calamares.calamares.pkexec.run" && subject.user == "${LIVE_USER}" && subject.active && subject.local) {
        return polkit.Result.YES;
    }
    return polkit.Result.NOT_HANDLED;
});
POLKIT_EOF
EOF
chmod 0755 "$ROOTFS/usr/share/initramfs-tools/scripts/casper-bottom/99molinux_live"

# Avoid duplicate calamares.desktop alongside Molinux's own install-molinux.desktop
if [ -f "$ROOTFS/usr/share/applications/calamares.desktop" ] && ! grep -q '^NoDisplay=true' "$ROOTFS/usr/share/applications/calamares.desktop"; then
    echo "NoDisplay=true" >> "$ROOTFS/usr/share/applications/calamares.desktop"
fi

# Rescue boot kernel param hook (molinux_rescue=1)
cat > "$ROOTFS/usr/bin/molinux-rescue-autostart" <<'EOF'
#!/bin/sh
grep -qw 'molinux_rescue=1' /proc/cmdline && exec /usr/bin/molinux-rescue
exit 0
EOF
chmod 0755 "$ROOTFS/usr/bin/molinux-rescue-autostart"
cat > "$ROOTFS/etc/xdg/autostart/molinux-rescue-mode.desktop" <<'EOF'
[Desktop Entry]
Name=Asistente Rescate Molinux
Exec=/usr/bin/molinux-rescue-autostart
Type=Application
X-GNOME-Autostart-enabled=true
EOF

chroot "$ROOTFS" bash -euo pipefail -c '
echo "molinux" > /etc/hostname
grep -q '^127\.0\.1\.1' /etc/hosts || echo "127.0.1.1	molinux" >> /etc/hosts
sed -i "s/^# *es_ES.UTF-8/es_ES.UTF-8/" /etc/locale.gen
locale-gen es_ES.UTF-8
update-locale LANG=es_ES.UTF-8 LANGUAGE=es_ES:es
ln -sf /usr/share/zoneinfo/Europe/Madrid /etc/localtime
echo "Europe/Madrid" > /etc/timezone
cat > /etc/default/keyboard <<KBD
XKBMODEL="pc105"
XKBLAYOUT="es"
XKBVARIANT=""
XKBOPTIONS=""
BACKSPACE="guess"
KBD
glib-compile-schemas /usr/share/glib-2.0/schemas || true
dconf update || true
ufw default deny incoming || true
ufw default allow outgoing || true
ufw --force enable || true
update-alternatives --set default.plymouth /usr/share/plymouth/themes/molinux-merlin/molinux-merlin.plymouth || true
update-initramfs -c -k all
! id -u molinux >/dev/null 2>&1 || { echo "FATAL: live user molinux must not exist in target rootfs" >&2; exit 1; }
rm -f /usr/sbin/policy-rc.d
apt-get clean
rm -rf /tmp/* /var/tmp/* /var/lib/apt/lists/*
'

echo "=== 6. Copying kernel + initrd & cleaning mounts ==="
cp -f "$ROOTFS"/boot/vmlinuz-* "$IMAGE/casper/vmlinuz"
cp -f "$ROOTFS"/boot/initrd.img-* "$IMAGE/casper/initrd"

cleanup

echo "=== 7. Compressing filesystem.squashfs (xz -Xbcj x86, <4 GiB ISO9660) ==="
rm -f "$IMAGE/casper/filesystem.squashfs"
mksquashfs "$ROOTFS" "$IMAGE/casper/filesystem.squashfs" -comp xz -Xbcj x86 -b 1M -noappend -wildcards -e "var/cache/apt/archives/*"
printf '%s\n' "$(du -sx --block-size=1 "$ROOTFS" | cut -f1)" > "$IMAGE/casper/filesystem.size"

echo "=== 8. Writing GRUB splash/menu, seed, manifest & ISO image ==="
cp -f "$SCRIPT_DIR/grub.cfg" "$IMAGE/boot/grub/grub.cfg"
cp -f "$SCRIPT_DIR/molinux.seed" "$IMAGE/preseed/molinux.seed"
if [ -f "$ROOTFS/usr/share/backgrounds/molinux/cervantes-splash-bg.jpg" ]; then
    cp -f "$ROOTFS/usr/share/backgrounds/molinux/cervantes-splash-bg.jpg" "$IMAGE/boot/grub/splash.jpg"
else
    cp -f "$REPO_ROOT/assets/installer/isolinux/back.jpg" "$IMAGE/boot/grub/splash.jpg"
fi
mkdir -p "$IMAGE/boot/grub/fonts"
[ -f "$ROOTFS/usr/share/grub/unicode.pf2" ] && cp -f "$ROOTFS/usr/share/grub/unicode.pf2" "$IMAGE/boot/grub/fonts/unicode.pf2"

echo 'Molinux 7.0 "Cervantes" (Ubuntu 26.04 LTS GNOME) - Release amd64' > "$IMAGE/.disk/info"
touch "$IMAGE/.disk/base_installable"
echo "full_cd/single" > "$IMAGE/.disk/cd_type"

(cd "$IMAGE" && find . -type f ! -name md5sum.txt -print0 | xargs -0 md5sum > md5sum.txt)

rm -f "$ISO_OUT"
grub-mkrescue -o "$ISO_OUT" "$IMAGE" -- -volid "MOLINUX_7_0"
[ -s "$ISO_OUT" ] || { echo "FATAL: grub-mkrescue failed to produce $ISO_OUT" >&2; exit 1; }
echo "=== ISO READY: $ISO_OUT ($(du -h "$ISO_OUT" | cut -f1)) ==="
