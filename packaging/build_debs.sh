#!/usr/bin/env bash
# Reproducible Ubuntu 26.04 LTS (resolute) .deb package builder for Molinux 7.0 «Cervantes» (GNOME 50).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
ASSETS="$REPO_ROOT/assets"
PORTS="$REPO_ROOT/ports"

RUST_RELEASE="${CARGO_TARGET_DIR:-${HOME}/molinux-rust-target}/release"
DRGEO_STAGE="${DRGEO_STAGE:-/tmp/drgeo_stage}"
XMORPH_STAGE="${XMORPH_STAGE:-/tmp/xmorph_stage}"
SINADURA_STAGE="${SINADURA_STAGE:-/tmp/sinadura_stage}"
DEFAULT_ROOTFS="${BUILD_ROOT:-${HOME}/molinux_2026_iso}/rootfs"
if [ -d "/tmp/molinux_seed/javahotpot" ]; then
    HOTPOT_ORIG="${HOTPOT_ORIG:-/tmp/molinux_seed/javahotpot}"
elif [ -d "$DEFAULT_ROOTFS/usr/share/javahotpot" ]; then
    HOTPOT_ORIG="${HOTPOT_ORIG:-$DEFAULT_ROOTFS/usr/share/javahotpot}"
else
    HOTPOT_ORIG="${HOTPOT_ORIG:-$ASSETS/apps/javahotpot}"
fi
if [ ! -d "$SINADURA_STAGE/usr/share/sinadura/lib" ] && [ -d "/tmp/molinux_seed/sinadura/usr/share/sinadura/lib" ]; then
    SINADURA_STAGE="/tmp/molinux_seed/sinadura"
elif [ ! -d "$SINADURA_STAGE/usr/share/sinadura/lib" ] && [ -d "$DEFAULT_ROOTFS/usr/share/sinadura/lib" ]; then
    mkdir -p /tmp/sinadura_stage/usr/share/sinadura /tmp/sinadura_stage/usr/bin
    cp -a "$DEFAULT_ROOTFS/usr/share/sinadura/." /tmp/sinadura_stage/usr/share/sinadura/
    cp -f "$DEFAULT_ROOTFS/usr/bin/sinadura-console" "$DEFAULT_ROOTFS/usr/bin/sinadura-gui" /tmp/sinadura_stage/usr/bin/ 2>/dev/null || true
    SINADURA_STAGE="/tmp/sinadura_stage"
fi

WORK_DIR="/tmp/molinux_deb_work"
OUT_DIR="${1:-/tmp/molinux_debs}"
VERSION="7.0.2604-1"

rm -rf "$WORK_DIR" "$OUT_DIR"
mkdir -p "$WORK_DIR" "$OUT_DIR"

new_pkg() {
    local name="$1" arch="$2" deps="$3" desc="$4" recommends="${5:-}"
    local root="$WORK_DIR/$name"
    rm -rf "$root"
    mkdir -p "$root/DEBIAN"
    cat > "$root/DEBIAN/control" <<EOF
Package: $name
Version: $VERSION
Section: education
Priority: optional
Architecture: $arch
Maintainer: oneypi <137641825+oypi@users.noreply.github.com>
Depends: $deps
EOF
    if [ -n "$recommends" ]; then
        echo "Recommends: $recommends" >> "$root/DEBIAN/control"
    fi
    cat >> "$root/DEBIAN/control" <<EOF
Description: $desc
 Molinux 7.0 «Cervantes» (Ubuntu 26.04 LTS GNOME 50 — Educación Castilla-La Mancha).
EOF
    echo "$root"
}

finish_pkg() {
    local name="$1" arch="$2"
    local root="$WORK_DIR/$name"
    find "$root" -name "icon-theme.cache" -delete || true
    chmod -R go-w "$root" || true
    for s in preinst postinst prerm postrm; do
        [ -f "$root/DEBIAN/$s" ] && chmod 0755 "$root/DEBIAN/$s"
    done
    dpkg-deb --root-owner-group --build "$root" "$OUT_DIR/${name}_${VERSION}_${arch}.deb"
}

echo "=== Verifying prebuilt stages ==="
RUST_BINS=(about-molinux geg gonvert gtkgraph i2e i2e-cli kard leibnitz molinux-fleet molinux-fleet-ctl molinux-freeze molinux-freeze-ctl molinux-rescue molinux-webapp mount-systray uda-welcome)
for b in "${RUST_BINS[@]}"; do
    [ -x "$RUST_RELEASE/$b" ] || { echo "Missing Rust binary: $RUST_RELEASE/$b" >&2; exit 1; }
done
[ -x "$DRGEO_STAGE/usr/bin/drgeo" ] || bash "$PORTS/c-ports/drgeo/build_drgeo.sh"
[ -x "$XMORPH_STAGE/usr/bin/gtkmorph" ] || bash "$PORTS/c-ports/xmorph/build_xmorph.sh"
[ -d "$SINADURA_STAGE/usr/share/sinadura/lib" ] || [ "${SKIP_LEGACY_JAVA:-0}" = "1" ] || bash "$PORTS/java-ports/sinadura/build_sinadura.sh"

# ------------------------------------------------------------------------------
# 1. molinux-rust-apps (amd64)
# ------------------------------------------------------------------------------
echo "=== Building molinux-rust-apps ==="
P="$(new_pkg molinux-rust-apps amd64 "libc6, libgtk-4-1, libadwaita-1-0, libwebkitgtk-6.0-4, libgstreamer1.0-0, libgstreamer-plugins-base1.0-0" "Aplicaciones educativas, gestión de flota escolar y modo protegido en Rust (GTK 4 / Libadwaita)")"
mkdir -p "$P/usr/bin" "$P/usr/share/applications" "$P/usr/share/pixmaps" \
    "$P/usr/share/i2e" "$P/usr/share/gonvert" "$P/usr/share/molinux/kard" \
    "$P/usr/share/uda-welcome" "$P/usr/share/gtkgraph" "$P/usr/share/leibnitz" \
    "$P/etc/molinux-freeze" "$P/etc/molinux-fleet" "$P/usr/share/initramfs-tools/scripts/init-bottom" \
    "$P/etc/systemd/system" "$P/usr/share/polkit-1/actions"

for b in "${RUST_BINS[@]}"; do
    install -Dm755 "$RUST_RELEASE/$b" "$P/usr/bin/$b"
done

cp -a "$ASSETS/apps/i2e/i2e.dict" "$P/usr/share/i2e/"
cp -a "$ASSETS/pixmaps/i2e.xpm" "$P/usr/share/pixmaps/"
cp -a "$ASSETS/apps/gonvert/gonvert_units.json" "$P/usr/share/gonvert/"
cp -a "$ASSETS/apps/gonvert/gonvert.png" "$P/usr/share/pixmaps/"
cp -a "$ASSETS/apps/kard/." "$P/usr/share/molinux/kard/"
cp -a "$ASSETS/pixmaps/kard.xpm" "$P/usr/share/pixmaps/"
mkdir -p "$P/usr/share/uda-welcome/data" "$P/usr/share/uda-welcome/images"
cp -f "$SCRIPT_DIR/molinux-artwork-2026/welcome-slides/configuration.xml" "$P/usr/share/uda-welcome/data/configuration.xml"
python3 "$SCRIPT_DIR/molinux-artwork-2026/gen_welcome_artwork.py" \
    "$REPO_ROOT" \
    "$P/usr/share/uda-welcome/images" \
    "-"
mkdir -p "$P/usr/share/icons/hicolor/256x256/apps"
python3 "$SCRIPT_DIR/molinux-artwork-2026/gen_icons_and_art.py" \
    "$REPO_ROOT" \
    "$P/usr/share/pixmaps/distributor-logo.png" \
    "/tmp/molinux_inst_icon_unused.png" \
    "/tmp/molinux_wp_tmp.jpg"
cp -f "$P/usr/share/pixmaps/distributor-logo.png" "$P/usr/share/icons/hicolor/256x256/apps/distributor-logo.png"
ln -sf distributor-logo.png "$P/usr/share/icons/hicolor/256x256/apps/molinux-logo.png"
rm -f /tmp/molinux_inst_icon_unused.png /tmp/molinux_wp_tmp.jpg /tmp/cervantes-intro.jpg /tmp/cervantes-splash-bg.jpg
cp -a "$ASSETS/apps/gtkgraph/generico_LNX.png" "$P/usr/share/gtkgraph/"
cp -a "$ASSETS/pixmaps/leibnitz.xpm" "$P/usr/share/leibnitz/"
cp -a "$ASSETS/pixmaps/sine.xpm" "$P/usr/share/pixmaps/"
cp -a "$ASSETS/molinux-artwork/home/help.png" "$P/usr/share/pixmaps/molinux-help.png"

cat > "$P/usr/share/applications/i2e.desktop" <<'EOF'
[Desktop Entry]
Name=i2e Diccionario
Comment=Diccionario Español/Inglés - Inglés/Español
Exec=i2e
Terminal=false
Type=Application
Icon=/usr/share/pixmaps/i2e.xpm
Categories=Edu-lengua;Education;
EOF

cat > "$P/usr/share/applications/geg.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Geg
GenericName[es]=Dibujante de ecuaciones
Comment[es]=Programa para dibujar funciones y ecuaciones matemáticas
Icon=/usr/share/pixmaps/sine.xpm
Exec=geg
Terminal=false
Categories=Edu-tecno;Education;Math;
EOF

cat > "$P/usr/share/applications/gtkgraph.desktop" <<'EOF'
[Desktop Entry]
Name=GTKGraph
Comment[es]=Calculadora gráfica de funciones 2D
Categories=Edu-tecno;Education;Math;
Exec=gtkgraph
Terminal=false
Type=Application
Icon=/usr/share/gtkgraph/generico_LNX.png
EOF

cat > "$P/usr/share/applications/leibnitz.desktop" <<'EOF'
[Desktop Entry]
Name=Leibnitz
Comment=Calculadora científica gráfica (Rust / GTK 4).
Exec=leibnitz
Icon=/usr/share/leibnitz/leibnitz.xpm
Terminal=false
Type=Application
Categories=Edu-tecno;Education;Math;
EOF

cat > "$P/usr/share/applications/gonvert.desktop" <<'EOF'
[Desktop Entry]
Name=Gonvert (Conversor de Unidades)
Comment=Convierte entre 51 categorías y 981 unidades físicas
Exec=gonvert
Icon=/usr/share/pixmaps/gonvert.png
Terminal=false
Type=Application
Categories=Edu-tecno;Education;Utility;
EOF

cat > "$P/usr/share/applications/kard.desktop" <<'EOF'
[Desktop Entry]
Name=Kard
Comment=Juego educativo de emparejar cartas
Exec=kard
Icon=/usr/share/pixmaps/kard.xpm
Terminal=false
Type=Application
Categories=Edu-juegos;Edu-primaria;Education;Game;
EOF

cat > "$P/usr/share/applications/uda-welcome.desktop" <<'EOF'
[Desktop Entry]
Name=Bienvenida a Molinux 7.0
Comment=Asistente multimedia de bienvenida a Molinux «Cervantes»
Exec=uda-welcome
Icon=/usr/share/pixmaps/distributor-logo.png
StartupWMClass=es.jccm.molinux.UdaWelcome
Terminal=false
Type=Application
Categories=Molinux;Utility;
EOF

cat > "$P/usr/share/applications/molinux-about.desktop" <<'EOF'
[Desktop Entry]
Name=Acerca de Molinux 7.0 y Créditos
Comment=Información institucional, historia y créditos completos
Exec=about-molinux
Icon=/usr/share/pixmaps/distributor-logo.png
StartupWMClass=es.jccm.molinux.AboutMolinux
Terminal=false
Type=Application
Categories=Molinux;System;
EOF

cat > "$P/usr/share/applications/mount-systray.desktop" <<'EOF'
[Desktop Entry]
Name=Monitor de Dispositivos Molinux
Comment=Acceso rápido UDisks2 para unidades extraíbles
Exec=mount-systray
Icon=drive-removable-media
Terminal=false
Type=Application
Categories=System;Molinux;
EOF

cat > "$P/usr/share/applications/molinux-rescue.desktop" <<'EOF'
[Desktop Entry]
Name=Rescate y Restauración Molinux
Comment=Herramienta de recuperación del sistema
Exec=pkexec /usr/bin/molinux-rescue
Icon=system-software-update
Terminal=false
Type=Application
Categories=System;Molinux;
EOF

cat > "$P/usr/share/applications/molinux-freeze.desktop" <<'EOF'
[Desktop Entry]
Name=Modo Protegido (Instantánea del Sistema)
Comment=Protege el sistema con contraseña amnésica y particiones persistentes (opcional)
Exec=pkexec /usr/bin/molinux-freeze
Icon=security-high
Terminal=false
Type=Application
Categories=System;Settings;Molinux;
EOF

cat > "$P/usr/share/applications/molinux-fleet.desktop" <<'EOF'
[Desktop Entry]
Name=Molinux Fleet (Despliegue de Portátiles)
Comment=Configuración masiva de Wi-Fi escolar, direcciones MAC, tabla clonado y Ansible
Exec=pkexec /usr/bin/molinux-fleet
Icon=network-workgroup
Terminal=false
Type=Application
Categories=System;Settings;Molinux;
EOF

cat > "$P/etc/molinux-freeze/config.json" <<'EOF'
{
  "mode": "Disabled",
  "thawed_reboots_left": 0,
  "backing": {
    "Tmpfs": {
      "tmpfs_size": "2048M"
    }
  },
  "persistent_backing_uuid": null,
  "persistent_partitions": [],
  "persistent_paths": [
    "/home/profesor",
    "/datos",
    "/var/spool/cups"
  ],
  "allow_user_session_banner": false,
  "auto_sync_clock": true
}
EOF

"$RUST_RELEASE/molinux-freeze-ctl" --config "$P/etc/molinux-freeze/config.json" install-hook --dry-run > "$P/usr/share/initramfs-tools/scripts/init-bottom/molinux-freeze" || true
python3 - <<PY
from pathlib import Path
hook_p = Path("$P/usr/share/initramfs-tools/scripts/init-bottom/molinux-freeze")
svc_p = Path("$P/etc/systemd/system/molinux-freeze-maintenance.service")
txt = hook_p.read_text(encoding="utf-8", errors="replace")
marker = "\n[Unit]\n"
if marker in txt:
    hook_txt, svc_txt = txt.split(marker, 1)
    hook_p.write_text(hook_txt + "\n", encoding="utf-8")
    svc_p.write_text("[Unit]\n" + svc_txt, encoding="utf-8")
PY
chmod 0755 "$P/usr/share/initramfs-tools/scripts/init-bottom/molinux-freeze"

cat > "$P/etc/systemd/system/molinux-fleet-provision.service" <<'EOF'
[Unit]
Description=Molinux Fleet — Aprovisionamiento automático por MAC si existe mac_map.csv
After=network-pre.target
ConditionPathExists=/etc/molinux-fleet/mac_map.csv

[Service]
Type=oneshot
ExecStart=/usr/bin/molinux-fleet-ctl apply-mac-map --csv-path /etc/molinux-fleet/mac_map.csv

[Install]
WantedBy=multi-user.target
EOF

cat > "$P/usr/share/polkit-1/actions/org.molinux.admin.policy" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE policyconfig PUBLIC "-//freedesktop//DTD PolicyKit Policy Configuration 1.0//EN" "http://www.freedesktop.org/standards/PolicyKit/1/policyconfig.dtd">
<policyconfig>
  <action id="org.molinux.freeze.pkexec">
    <description>Configurar Modo Protegido Amnésico Molinux</description>
    <message>Se requiere autorización de administrador para gestionar el Modo Protegido</message>
    <defaults><allow_any>auth_admin</allow_any><allow_inactive>auth_admin</allow_inactive><allow_active>auth_admin_keep</allow_active></defaults>
    <annotate key="org.freedesktop.policykit.exec.path">/usr/bin/molinux-freeze</annotate>
    <annotate key="org.freedesktop.policykit.exec.allow_gui">true</annotate>
  </action>
  <action id="org.molinux.fleet.pkexec">
    <description>Configurar Flota Escolar Molinux Fleet</description>
    <message>Se requiere autorización de administrador para gestionar redes y flota escolar</message>
    <defaults><allow_any>auth_admin</allow_any><allow_inactive>auth_admin</allow_inactive><allow_active>auth_admin_keep</allow_active></defaults>
    <annotate key="org.freedesktop.policykit.exec.path">/usr/bin/molinux-fleet</annotate>
    <annotate key="org.freedesktop.policykit.exec.allow_gui">true</annotate>
  </action>
  <action id="org.molinux.tcos.pkexec">
    <description>Control de Aula TcosMonitor / TcosConfig</description>
    <message>Se requiere autorización de administrador para abrir la consola de aula TCOS</message>
    <defaults><allow_any>auth_admin</allow_any><allow_inactive>auth_admin</allow_inactive><allow_active>auth_admin_keep</allow_active></defaults>
    <annotate key="org.freedesktop.policykit.exec.path">/usr/bin/tcosmonitor</annotate>
    <annotate key="org.freedesktop.policykit.exec.allow_gui">true</annotate>
  </action>
  <action id="org.molinux.tcosconfig.pkexec">
    <description>Configurar Imágenes de Red TCOS PXE</description>
    <message>Se requiere autorización de administrador para gestionar imágenes TCOS</message>
    <defaults><allow_any>auth_admin</allow_any><allow_inactive>auth_admin</allow_inactive><allow_active>auth_admin_keep</allow_active></defaults>
    <annotate key="org.freedesktop.policykit.exec.path">/usr/bin/tcosconfig</annotate>
    <annotate key="org.freedesktop.policykit.exec.allow_gui">true</annotate>
  </action>
  <action id="org.molinux.nanny.pkexec">
    <description>Control Parental Nanny NG</description>
    <message>Se requiere autorización de administrador para modificar reglas de control parental</message>
    <defaults><allow_any>auth_admin</allow_any><allow_inactive>auth_admin</allow_inactive><allow_active>auth_admin_keep</allow_active></defaults>
    <annotate key="org.freedesktop.policykit.exec.path">/usr/bin/nanny-admin-console</annotate>
    <annotate key="org.freedesktop.policykit.exec.allow_gui">true</annotate>
  </action>
</policyconfig>
EOF

finish_pkg molinux-rust-apps amd64

# ------------------------------------------------------------------------------
# 2. molinux-edu-c-ports (amd64)
# ------------------------------------------------------------------------------
echo "=== Building molinux-edu-c-ports ==="
P="$(new_pkg molinux-edu-c-ports amd64 "libc6, libgtk2.0-0t64, libfftw3-double3, guile-3.0-libs" "Puertos nativos amd64 de Dr. Geo 1.1.0 y GtkMorph/Xmorph para Molinux 7.0")"
cp -a "$DRGEO_STAGE/." "$P/"
cp -a "$XMORPH_STAGE/." "$P/"
mkdir -p "$P/usr/share/applications" "$P/usr/share/pixmaps"
cp -a "$ASSETS/pixmaps/gtkmorph.png" "$P/usr/share/pixmaps/"
[ -f "$DRGEO_STAGE/usr/share/drgeo/glade/drgeo.png" ] && cp -a "$DRGEO_STAGE/usr/share/drgeo/glade/drgeo.png" "$P/usr/share/pixmaps/"

cat > "$P/usr/share/applications/drgeo.desktop" <<'EOF'
[Desktop Entry]
Name=Dr. Geo
Comment=Geometría interactiva y construcciones en el aula
Exec=drgeo
Icon=/usr/share/pixmaps/drgeo.png
Terminal=false
Type=Application
Categories=Edu-tecno;Education;Math;
EOF

cat > "$P/usr/share/applications/gtkmorph.desktop" <<'EOF'
[Desktop Entry]
Name=GTK Morph
Comment=Programa de morphing de imágenes digitales
Exec=gtkmorph
Icon=/usr/share/pixmaps/gtkmorph.png
Terminal=false
Type=Application
Categories=Edu-audiovi;Graphics;
EOF

cat > "$P/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
ldconfig
EOF
chmod 0755 "$P/DEBIAN/postinst"
finish_pkg molinux-edu-c-ports amd64

# ------------------------------------------------------------------------------
# 3. molinux-edu-java-ports (all)
# ------------------------------------------------------------------------------
if [ -d "$SINADURA_STAGE/usr/share/sinadura/lib" ] && [ -d "$HOTPOT_ORIG" ]; then
echo "=== Building molinux-edu-java-ports ==="
P="$(new_pkg molinux-edu-java-ports all "openjdk-21-jre, libswt-gtk-4-java, libswt-cairo-gtk-4-jni, opensc-pkcs11, pcscd, molinux-rust-apps" "Sinadura 2.1.0 (OpenJDK 21 + DNIe), Java Hot Potatoes, CrosswordBuilder y Animalandia")"
cp -a "$SINADURA_STAGE/." "$P/"
mkdir -p "$P/usr/share/javahotpot" "$P/usr/share/molinux/crosswordbuilder" "$P/usr/share/applications" "$P/usr/share/pixmaps" "$P/usr/bin"
cp -a "$HOTPOT_ORIG/." "$P/usr/share/javahotpot/"
install -Dm755 "$PORTS/java-ports/javahotpot/bin/javahotpot" "$P/usr/bin/javahotpot"
cp -a "$PORTS/crosswordbuilder-web/." "$P/usr/share/molinux/crosswordbuilder/"

cat > "$P/usr/bin/crosswordbuilder" <<'EOF'
#!/usr/bin/env bash
exec molinux-webapp --portal crossword --profile crossword
EOF
chmod 0755 "$P/usr/bin/crosswordbuilder"

cp -a "$ASSETS/pixmaps/sinadura48.png" "$P/usr/share/pixmaps/"
cp -a "$ASSETS/pixmaps/javahotpot.png" "$P/usr/share/pixmaps/"
cp -a "$ASSETS/pixmaps/cross.png" "$P/usr/share/pixmaps/"
cp -a "$ASSETS/apps/animalandia/animalandia.png" "$P/usr/share/pixmaps/"

cat > "$P/usr/share/applications/sinadura.desktop" <<'EOF'
[Desktop Entry]
Name=Sinadura (Firma Digital PDF / DNIe)
Comment=Firma electrónica de archivos PDF con DNIe y FNMT (OpenJDK 21 + OpenSC)
Exec=sinadura-gui
Icon=/usr/share/pixmaps/sinadura48.png
Terminal=false
Type=Application
StartupNotify=true
Categories=Office;Education;Molinux;
EOF

cat > "$P/usr/share/applications/javahotpot.desktop" <<'EOF'
[Desktop Entry]
Name=Java Hot Potatoes
Comment[es]=Aplicación educativa para generar ejercicios interactivos web
Exec=javahotpot
Icon=/usr/share/pixmaps/javahotpot.png
Terminal=false
Type=Application
Categories=Edu-primaria;Education;
EOF

cat > "$P/usr/share/applications/crosswordbuilder.desktop" <<'EOF'
[Desktop Entry]
Name=CrossWord Builder
Comment=Generador de crucigramas interactivos (offline)
Exec=crosswordbuilder
Icon=/usr/share/pixmaps/cross.png
Terminal=false
Type=Application
Categories=Edu-primaria;Education;
EOF

cat > "$P/usr/share/applications/animalandia.desktop" <<'EOF'
[Desktop Entry]
Name=Animalandia
Comment=Enciclopedia visual de zoología Animalandia
Exec=molinux-webapp --url https://animalandia.educa.madrid.org/ --title Animalandia --profile animalandia
Icon=/usr/share/pixmaps/animalandia.png
Terminal=false
Type=Application
Categories=Edu-infantil;Education;
EOF

finish_pkg molinux-edu-java-ports all
else
echo "=== Skipping molinux-edu-java-ports (SKIP_LEGACY_JAVA=1 or external legacy JARs absent) ==="
fi

# ------------------------------------------------------------------------------
# 4. molinux-tcos-ng (all) — Libadwaita / GTK 4
# ------------------------------------------------------------------------------
echo "=== Building molinux-tcos-ng ==="
P="$(new_pkg molinux-tcos-ng all "python3, python3-gi, gir1.2-gtk-4.0, gir1.2-adw-1, iproute2" "Suite de gestión de aula TCOS-NG (Python 3 + GTK 4 + Libadwaita)")"
mkdir -p "$P/usr/share/tcos-ng" "$P/usr/bin" "$P/etc/tcos/secrets" "$P/usr/share/applications" "$P/usr/share/pixmaps"
chmod 0700 "$P/etc/tcos/secrets"
cat > "$P/etc/tcos/agent.conf" <<'EOF'
# TCOS Student Agent: fail-closed unless /etc/tcos/secrets/tcosxmlrpc-passwd existe con permisos 0600
# Cambie ALLOW_REMOTE_EXEC=1 solo si su centro requiere órdenes remotas explícitas del docente
ALLOW_REMOTE_EXEC=0
EOF
cp -a "$PORTS/tcos-ng/tcos_ng" "$P/usr/share/tcos-ng/"
cp -a "$PORTS/tcos-ng/ui" "$P/usr/share/tcos-ng/"
[ -d "$PORTS/tcos-ng/images" ] && cp -a "$PORTS/tcos-ng/images" "$P/usr/share/tcos-ng/"
[ -d "$PORTS/tcos-ng/etc" ] && cp -a "$PORTS/tcos-ng/etc/." "$P/etc/tcos/"
for f in "$PORTS/tcos-ng/bin/"*; do
    install -Dm755 "$f" "$P/usr/bin/$(basename "$f")"
done
cp -a "$ASSETS/pixmaps/tcos-icon-32x32.png" "$P/usr/share/pixmaps/"

cat > "$P/usr/share/applications/tcosmonitor.desktop" <<'EOF'
[Desktop Entry]
Name=TcosMonitor (Control de Aula)
Comment=Monitorizar y gestionar equipos del aula TCOS
Exec=pkexec /usr/bin/tcosmonitor
Icon=/usr/share/pixmaps/tcos-icon-32x32.png
Terminal=false
Type=Application
Categories=Education;System;Settings;Molinux;
EOF

cat > "$P/usr/share/applications/tcosconfig.desktop" <<'EOF'
[Desktop Entry]
Name=TcosConfig (Imágenes PXE)
Comment=Generar configuración de arranque PXE / GRUB amd64 para aula
Exec=pkexec /usr/bin/tcosconfig
Icon=/usr/share/pixmaps/tcos-icon-32x32.png
Terminal=false
Type=Application
Categories=System;Settings;Molinux;
EOF

cat > "$P/usr/share/applications/tcos-configurator.desktop" <<'EOF'
[Desktop Entry]
Name=Configurador Servidor TCOS
Comment=Configurar servicios de aula y cuentas TCOS
Exec=pkexec /usr/bin/tcos-configurator
Icon=/usr/share/pixmaps/tcos-icon-32x32.png
Terminal=false
Type=Application
Categories=System;Settings;
EOF

finish_pkg molinux-tcos-ng all

# ------------------------------------------------------------------------------
# 5. molinux-sync-nanny (all) — Libadwaita / GTK 4
# ------------------------------------------------------------------------------
echo "=== Building molinux-sync-nanny ==="
P="$(new_pkg molinux-sync-nanny all "python3, python3-gi, gir1.2-gtk-4.0, gir1.2-adw-1, nftables" "MolinuxSync-NG y Control Parental Nanny-NG (Libadwaita + nftables)" "syncevolution")"
mkdir -p "$P/usr/share/molinuxsync-ng" "$P/usr/share/nanny-ng" "$P/usr/bin" "$P/etc/nanny/applists" \
    "$P/usr/share/applications" "$P/usr/share/pixmaps"

cp -a "$PORTS/molinuxsync-ng/molinuxsync_ng" "$P/usr/share/molinuxsync-ng/"
[ -d "$PORTS/molinuxsync-ng/ui" ] && cp -a "$PORTS/molinuxsync-ng/ui" "$P/usr/share/molinuxsync-ng/"
[ -d "$PORTS/molinuxsync-ng/pixmaps" ] && cp -a "$PORTS/molinuxsync-ng/pixmaps" "$P/usr/share/molinuxsync-ng/"
install -Dm755 "$PORTS/molinuxsync-ng/bin/molinuxsync" "$P/usr/bin/molinuxsync"

cp -a "$PORTS/nanny-ng/nanny_ng" "$P/usr/share/nanny-ng/"
for f in "$PORTS/nanny-ng/bin/"*; do
    install -Dm755 "$f" "$P/usr/bin/$(basename "$f")"
done

cp -a "$ASSETS/pixmaps/molinuxsync.png" "$P/usr/share/pixmaps/"
cp -a "$ASSETS/pixmaps/nanny.png" "$P/usr/share/pixmaps/"

cat > "$P/etc/nanny/applists/browsers" <<'EOF'
firefox
molinux-webapp
chromium
epiphany
EOF

cat > "$P/usr/share/applications/molinuxsync.desktop" <<'EOF'
[Desktop Entry]
Name=Molinux Sync
Comment=Sincronización PIM y calendario (SyncEvolution)
Exec=molinuxsync
Icon=/usr/share/pixmaps/molinuxsync.png
Terminal=false
Type=Application
Categories=Office;Utility;Molinux;
EOF

cat > "$P/usr/share/applications/nanny-admin-console.desktop" <<'EOF'
[Desktop Entry]
Name=Control Parental (Nanny NG)
Comment=Consola de control parental y horarios con nftables
Exec=pkexec /usr/bin/nanny-admin-console
Icon=/usr/share/pixmaps/nanny.png
Terminal=false
Type=Application
Categories=System;Settings;Molinux;
EOF

finish_pkg molinux-sync-nanny all

# ------------------------------------------------------------------------------
# 6. molinux-artwork-2026 (all) — GNOME 50 + GDM3 + Plymouth + Wallpapers
# ------------------------------------------------------------------------------
echo "=== Building molinux-artwork-2026 ==="
P="$(new_pkg molinux-artwork-2026 all "gdm3, plymouth, yaru-theme-gtk, yaru-theme-gnome-shell, papirus-icon-theme" "Fondos históricos de CLM, tema GDM3 moderno, Plymouth, documentación y artefactos clásicos")"
mkdir -p \
    "$P/usr/share/backgrounds/molinux" \
    "$P/usr/share/gnome-background-properties" \
    "$P/usr/share/themes" \
    "$P/usr/share/icons" \
    "$P/usr/share/sounds/molinux" \
    "$P/usr/share/molinux-artwork/home" \
    "$P/usr/share/molinux-docs/html" \
    "$P/usr/share/libreoffice/program" \
    "$P/usr/share/plymouth/themes/molinux-merlin" \
    "$P/usr/share/gdm/dconf" \
    "$P/etc/dconf/db/gdm.d"

# Preserve all historical Castilla-La Mancha wallpapers + copy new 2026 CLM wallpapers & credits + generate derived tree wallpaper
cp -a "$ASSETS/wallpapers/"*.jpg "$P/usr/share/backgrounds/molinux/"
cp -a "$ASSETS/wallpapers/CREDITOS_FONDOS_2026.txt" "$P/usr/share/backgrounds/molinux/"
ln -s /usr/share/backgrounds/molinux/molinux-wallpaper.jpg "$P/usr/share/backgrounds/molinux-wallpaper.jpg"
mkdir -p "$P/usr/share/molinux-artwork/home"
python3 "$SCRIPT_DIR/molinux-artwork-2026/gen_icons_and_art.py" \
    "$REPO_ROOT" \
    "$P/usr/share/molinux-artwork/home/distributor-logo.png" \
    "/tmp/molinux_inst_unused.png" \
    "$P/usr/share/backgrounds/molinux/molinux-7-cervantes.jpg"
rm -f /tmp/molinux_inst_unused.png "$P/usr/share/molinux-artwork/home/distributor-logo.png"

python3 - <<PY
from pathlib import Path
dst_props = Path("$P/usr/share/gnome-background-properties")
extra_2026 = """  <wallpaper>
    <name>Cervantes 01 · Molinos de Consuegra (Jebulon · PD)</name>
    <filename>/usr/share/backgrounds/molinux/cervantes-01-consuegra.jpg</filename>
    <options>zoom</options>
    <shade_type>solid</shade_type>
  </wallpaper>
  <wallpaper>
    <name>Cervantes 02 · Campo de Criptana (Zarateman · CC0)</name>
    <filename>/usr/share/backgrounds/molinux/cervantes-02-criptana.jpg</filename>
    <options>zoom</options>
    <shade_type>solid</shade_type>
  </wallpaper>
  <wallpaper>
    <name>Cervantes 03 · Toledo y el Tajo (Diliff · CC BY 2.5)</name>
    <filename>/usr/share/backgrounds/molinux/cervantes-03-toledo.jpg</filename>
    <options>zoom</options>
    <shade_type>solid</shade_type>
  </wallpaper>
  <wallpaper>
    <name>Cervantes 04 · Casas Colgadas de Cuenca (Diego Delso · CC BY-SA 4.0)</name>
    <filename>/usr/share/backgrounds/molinux/cervantes-04-cuenca.jpg</filename>
    <options>zoom</options>
    <shade_type>solid</shade_type>
  </wallpaper>
  <wallpaper>
    <name>Cervantes 05 · Lagunas de Ruidera (M.Peinado · CC BY 2.0)</name>
    <filename>/usr/share/backgrounds/molinux/cervantes-05-ruidera.jpg</filename>
    <options>zoom</options>
    <shade_type>solid</shade_type>
  </wallpaper>
  <wallpaper>
    <name>Molinux 7.0 «Cervantes» · Árbol CLM</name>
    <filename>/usr/share/backgrounds/molinux/molinux-7-cervantes.jpg</filename>
    <options>zoom</options>
    <shade_type>solid</shade_type>
  </wallpaper>
"""
for name in ["molinux-default-wallpaper.xml", "molinux-wallpapers.xml"]:
    src = Path("$ASSETS/wallpapers") / name
    if src.is_file():
        txt = src.read_text(encoding="utf-8", errors="replace")
        txt = txt.replace("/usr/share/backgrounds/", "/usr/share/backgrounds/molinux/")
        if name == "molinux-default-wallpaper.xml":
            txt = txt.replace("molinux-wallpaper.jpg", "cervantes-01-consuegra.jpg").replace("molinux-wallpaper-panoramico.jpg", "cervantes-01-consuegra.jpg")
        elif "<wallpapers>" in txt:
            txt = txt.replace("<wallpapers>\n", "<wallpapers>\n" + extra_2026, 1)
        (dst_props / name).write_text(txt, encoding="utf-8")
PY

# Archive themes & cursors optionally available in GNOME Tweaks
cp -a "$ASSETS/themes/Molino" "$P/usr/share/themes/"
cp -a "$ASSETS/themes/New Wave" "$P/usr/share/themes/"
cp -a "$ASSETS/icons/Molino" "$P/usr/share/icons/"
mkdir -p "$P/usr/share/icons/Obsidian"
cp -a "$ASSETS/icons/Obsidian/index.theme" "$P/usr/share/icons/Obsidian/"
cp -a "$ASSETS/icons/Obsidian/cursors" "$P/usr/share/icons/Obsidian/"
cp -a "$ASSETS/sounds/." "$P/usr/share/sounds/molinux/"

# Browser Start Page, Fastfetch ASCII Emblem, Offline Guides & LibreOffice Splash
cp -a "$ASSETS/molinux-artwork/home/." "$P/usr/share/molinux-artwork/home/"
cp -a "$SCRIPT_DIR/molinux-artwork-2026/home/index.html" "$P/usr/share/molinux-artwork/home/index.html"
mkdir -p "$P/usr/share/molinux-artwork/fastfetch"
cp -a "$SCRIPT_DIR/molinux-artwork-2026/molino_heraldico.svg" "$P/usr/share/molinux-artwork/molino_heraldico.svg"
cp -a "$SCRIPT_DIR/molinux-artwork-2026/molino_heraldico.png" "$P/usr/share/molinux-artwork/molino_heraldico.png"
cp -a "$SCRIPT_DIR/molinux-artwork-2026/fastfetch/molinux-ascii.ansi" "$P/usr/share/molinux-artwork/fastfetch/molinux-ascii.ansi"
cp -a "$SCRIPT_DIR/molinux-artwork-2026/fastfetch/molinux-ascii.txt" "$P/usr/share/molinux-artwork/fastfetch/molinux-ascii.txt"
cp -a "$ASSETS/molinux-docs/." "$P/usr/share/molinux-docs/"
python3 "$SCRIPT_DIR/molinux-artwork-2026/render_docs.py" "$REPO_ROOT" "$P/usr/share/molinux-docs/html"
ln -sf ../../molinux-docs/html "$P/usr/share/molinux-artwork/home/docs"
ln -sf ../molinux-artwork/home/index.html "$P/usr/share/molinux-docs/index.html"
cp -a "$ASSETS/openoffice/openintro_molinux.bmp" "$P/usr/share/libreoffice/program/openintro_molinux.bmp"

# Modern GDM3 Greeter configuration (GDM reads /usr/share/gdm/dconf/* via generate-config)
cat > "$P/usr/share/gdm/dconf/90-molinux-greeter" <<'EOF'
[org/gnome/login-screen]
logo='/usr/share/pixmaps/distributor-logo.png'
banner-message-enable=true
banner-message-text='Molinux 7.0 «Cervantes» · Edición Comunitaria Castilla-La Mancha'
enable-smartcard-authentication=true

[org/gnome/desktop/interface]
gtk-theme='Yaru-red'
icon-theme='Papirus'
cursor-theme='Yaru'
accent-color='red'
color-scheme='prefer-light'
font-name='Ubuntu Sans 11'

[org/gnome/desktop/background]
picture-uri='file:///usr/share/backgrounds/molinux/cervantes-01-consuegra.jpg'
picture-uri-dark='file:///usr/share/backgrounds/molinux/cervantes-01-consuegra.jpg'
EOF
cp -f "$P/usr/share/gdm/dconf/90-molinux-greeter" "$P/etc/dconf/db/gdm.d/01-molinux-greeter"

# Plymouth Theme (horizontal Molinux 7.0 windmill emblem + Consuegra dark-crimson background, zero 6.2 watermark)
cp -a "$SCRIPT_DIR/molinux-artwork-2026/plymouth/molinux-merlin.plymouth" "$P/usr/share/plymouth/themes/molinux-merlin/"
cp -a "$SCRIPT_DIR/molinux-artwork-2026/plymouth/molinux-merlin.script" "$P/usr/share/plymouth/themes/molinux-merlin/"
cp -a "$ASSETS/plymouth-molinux/progress_dot_off.png" "$P/usr/share/plymouth/themes/molinux-merlin/"
cp -a "$ASSETS/plymouth-molinux/progress_dot_on.png" "$P/usr/share/plymouth/themes/molinux-merlin/"
cp -a "$P/usr/share/molinux-artwork/home/molinux_logo_horizontal.png" "$P/usr/share/plymouth/themes/molinux-merlin/molinux_logo.png"
python3 - <<PY
from PIL import Image
im = Image.open("$P/usr/share/backgrounds/molinux/cervantes-splash-bg.jpg")
im.save("$P/usr/share/plymouth/themes/molinux-merlin/splash_bg.png")
PY

cat > "$P/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
[ -d "/usr/share/icons/Molino" ] && gtk-update-icon-cache -f -t "/usr/share/icons/Molino" || true
if command -v dconf >/dev/null 2>&1; then
    dconf update || true
fi
if [ -x /usr/share/gdm/generate-config ] && id gdm >/dev/null 2>&1; then
    /usr/share/gdm/generate-config || true
fi
if command -v update-alternatives >/dev/null 2>&1; then
    update-alternatives --install /usr/share/plymouth/themes/default.plymouth default.plymouth \
        /usr/share/plymouth/themes/molinux-merlin/molinux-merlin.plymouth 200 || true
fi
EOF
chmod 0755 "$P/DEBIAN/postinst"
finish_pkg molinux-artwork-2026 all

# ------------------------------------------------------------------------------
# 7. molinux-desktop-2026 (all) — GNOME 50 + Dock + App Grid Folders + Skel
# ------------------------------------------------------------------------------
echo "=== Building molinux-desktop-2026 ==="
P="$(new_pkg molinux-desktop-2026 all "dbus-user-session, gnome-shell, gdm3, ubuntu-session, ubuntu-settings, gnome-shell-ubuntu-extensions, gnome-control-center, nautilus, ptyxis, gnome-software, gnome-software-plugin-flatpak, flatpak, papirus-icon-theme, yaru-theme-gtk, yaru-theme-gnome-shell, molinux-artwork-2026, molinux-rust-apps, molinux-educamosclm" "Escritorio GNOME 50 moderno para Molinux 7.0 «Cervantes», sin iconos sin contraste y con /etc/skel")"
mkdir -p \
    "$P/usr/share/glib-2.0/schemas" \
    "$P/usr/share/desktop-directories" \
    "$P/usr/share/pixmaps" \
    "$P/usr/lib" \
    "$P/etc/dconf/profile" \
    "$P/etc/dconf/db/local.d" \
    "$P/etc/sysctl.d" \
    "$P/etc/udisks2" \
    "$P/etc/polkit-1/rules.d" \
    "$P/etc/apt/apt.conf.d" \
    "$P/etc/apparmor.d" \
    "$P/etc/ssh/sshd_config.d" \
    "$P/etc/default/grub.d" \
    "$P/etc/dpkg/origins" \
    "$P/etc/xdg/fastfetch" \
    "$P/etc/profile.d" \
    "$P/etc/skel/.config/autostart" \
    "$P/etc/skel/.config/fastfetch" \
    "$P/etc/skel/.config/neofetch" \
    "$P/etc/skel/Escritorio" \
    "$P/etc/skel/Templates"

cat > "$P/etc/dconf/profile/user" <<'EOF'
user-db:user
system-db:local
EOF

cat > "$P/etc/dconf/db/local.d/01-molinux-folders" <<'EOF'
[org/gnome/desktop/app-folders]
folder-children=['EducacionCLM', 'RoboticaDigitalizacion', 'FlotaAula', 'ClasicosMolinux']

[org/gnome/desktop/app-folders/folders/EducacionCLM]
name='Educación y Ciencia'
apps=['ch.openboard.OpenBoard.desktop', 'org.kde.gcompris.desktop', 'vokoscreenNG.desktop', 'com.github.jeromerobert.pdfarranger.desktop', 'org.stellarium.Stellarium.desktop', 'org.kde.step.desktop', 'org.kde.kalzium.desktop', 'org.kde.kalzium_cml.desktop', 'org.openchemistry.Avogadro2.desktop', 'bkchem.desktop', 'org.kde.kgeography.desktop', 'io.github.wxmaxima_developers.wxMaxima.desktop', 'org.octave.Octave.desktop', 'calibre-gui.desktop', 'calibre-ebook-viewer.desktop', 'calibre-ebook-edit.desktop', 'calibre-lrfviewer.desktop', 'manual-profesorado-molinux.desktop', 'guia-estudiante-molinux.desktop']
categories=['Education', 'Science', 'Math', 'Chemistry', 'Physics', 'Astronomy', 'Geography', 'Edu-infantil', 'Edu-primaria', 'Edu-secundaria', 'Edu-lengua', 'Edu-tecno', 'Edu-audiovi', 'Edu-juegos']

[org/gnome/desktop/app-folders/folders/RoboticaDigitalizacion]
name='Robótica y Digitalización'
apps=['net.launchpad.code.simulide.desktop', 'logisim.desktop', 'tkgate.desktop', 'org.kicad.kicad.desktop', 'org.kicad.eeschema.desktop', 'org.kicad.pcbnew.desktop', 'org.kicad.gerbview.desktop', 'org.kicad.pcbcalculator.desktop', 'org.kicad.bitmap2component.desktop', 'org.thonny.Thonny.desktop', 'arduino.desktop', 'org.fritzing.Fritzing.desktop', 'blender.desktop', 'librecad.desktop', 'sweethome3d.desktop', 'openscad.desktop', 'qelectrotech.desktop', 'gimp.desktop', 'org.inkscape.Inkscape.desktop', 'org.kde.krita.desktop', 'org.kde.kdenlive.desktop', 'audacity.desktop', 'mscore3.desktop', 'lmms.desktop', 'scribus.desktop', 'geany.desktop', 'drgeo.desktop', 'gtkmorph.desktop']
categories=['Engineering', 'Electronics', '3DGraphics', '2DGraphics', 'Video']

[org/gnome/desktop/app-folders/folders/FlotaAula]
name='Aula y Administración TIC'
apps=['tcosmonitor.desktop', 'tcosconfig.desktop', 'tcos-configurator.desktop', 'molinux-fleet.desktop', 'molinux-freeze.desktop', 'nanny-admin-console.desktop', 'molinux-rescue.desktop', 'manual-direccion-molinux.desktop']

[org/gnome/desktop/app-folders/folders/ClasicosMolinux]
name='Molinux Clásico'
categories=['Molinux']
EOF

cat > "$P/etc/sysctl.d/90-molinux-hardening.conf" <<'EOF'
# Molinux 7.0 «Cervantes» — Endurecimiento escolar anti-exploits y anti-sabotaje
kernel.kptr_restrict = 2
kernel.dmesg_restrict = 1
kernel.unprivileged_bpf_disabled = 1
kernel.yama.ptrace_scope = 2
kernel.sysrq = 0
kernel.kexec_load_disabled = 1
vm.unprivileged_userfaultfd = 0
fs.protected_symlinks = 1
fs.protected_hardlinks = 1
fs.protected_fifos = 2
fs.protected_regular = 2
fs.suid_dumpable = 0
dev.tty.ldisc_autoload = 0
net.ipv4.conf.all.rp_filter = 1
net.ipv4.conf.all.accept_redirects = 0
net.ipv4.conf.all.send_redirects = 0
net.ipv6.conf.all.accept_redirects = 0
net.ipv4.icmp_echo_ignore_broadcasts = 1
EOF

cat > "$P/etc/ssh/sshd_config.d/90-molinux-hardening.conf" <<'EOF'
# Molinux 7.0: restringe SSH/Ansible a cuentas administradoras e impide túneles por alumnos
PermitRootLogin no
AllowGroups sudo adm
MaxAuthTries 4
AllowTcpForwarding no
X11Forwarding no
AllowAgentForwarding no
EOF

cat > "$P/etc/udisks2/mount_options.conf" <<'EOF'
# Montaje seguro de pendrives USB en centros: impide ejecución directa o binarios SUID
[defaults]
defaults=nosuid,nodev,noexec
EOF

cat > "$P/etc/polkit-1/rules.d/50-molinux-school-lockdown.rules" <<'EOF'
// Molinux 7.0: impide a usuarios estándar modificar red de centro, hotspots, discos internos o reloj
polkit.addRule(function(action, subject) {
    if (subject.isInGroup("sudo") || subject.isInGroup("adm")) {
        return polkit.Result.NOT_HANDLED;
    }
    var id = action.id;
    if (id == "org.freedesktop.NetworkManager.settings.modify.system" ||
        id == "org.freedesktop.NetworkManager.settings.modify.hostname" ||
        id == "org.freedesktop.NetworkManager.wifi.share.open" ||
        id == "org.freedesktop.NetworkManager.wifi.share.protected" ||
        id == "org.freedesktop.udisks2.filesystem-mount-system" ||
        id == "org.freedesktop.udisks2.filesystem-mount-other-seat" ||
        id == "org.freedesktop.udisks2.modify-device" ||
        id == "org.freedesktop.udisks2.encrypted-unlock-system" ||
        id == "org.freedesktop.timedate1.set-time" ||
        id == "org.freedesktop.timedate1.set-timezone" ||
        id == "org.freedesktop.hostname1.set-static-hostname") {
        return polkit.Result.AUTH_ADMIN;
    }
    return polkit.Result.NOT_HANDLED;
});
EOF

cat > "$P/etc/apt/apt.conf.d/51molinux-unattended-upgrades" <<'EOF'
APT::Periodic::Update-Package-Lists "1";
APT::Periodic::Unattended-Upgrade "1";
APT::Periodic::AutocleanInterval "7";
EOF

cp -a "$SCRIPT_DIR/molinux-desktop-2026/90_molinux-desktop.gschema.override" "$P/usr/share/glib-2.0/schemas/"
cp -a "$ASSETS/desktop-directories/." "$P/usr/share/desktop-directories/"
cp -a "$ASSETS/pixmaps/Carpetas_EducLNX.png" "$P/usr/share/pixmaps/"

cat > "$P/etc/profile.d/molinux-7.sh" <<'EOF'
export MOLINUX_VERSION="7.0"
export MOLINUX_CODENAME="Cervantes"
# Clean light high-contrast GTK2 fallback theme for legacy apps (Dr. Geo / GtkMorph)
[ -f /usr/share/themes/Yaru-red/gtk-2.0/gtkrc ] && export GTK2_RC_FILES="/usr/share/themes/Yaru-red/gtk-2.0/gtkrc"
EOF

# Restore skel templates & desktop shortcuts without colliding with bash package files
cp -a "$ASSETS/skel/Templates/." "$P/etc/skel/Templates/"
cp -a "$ASSETS/skel/.tomboy" "$P/etc/skel/" 2>/dev/null || true
cat > "$P/etc/skel/.config/autostart/uda-welcome.desktop" <<'EOF'
[Desktop Entry]
Name=Bienvenida Molinux 7.0
Exec=/usr/bin/uda-welcome
Type=Application
X-GNOME-Autostart-enabled=true
EOF
cp -a "$SCRIPT_DIR/molinux-educamosclm/desktop/educamosclm-portal.desktop" "$P/etc/skel/Escritorio/"
cp -a "$SCRIPT_DIR/molinux-educamosclm/desktop/guia-estudiante-molinux.desktop" "$P/etc/skel/Escritorio/"
chmod 0755 "$P/etc/skel/Escritorio/"*.desktop || true

cat > "$P/etc/molinux-release" <<'EOF'
MOLINUX_ID=molinux
MOLINUX_VERSION="7.0"
MOLINUX_NAME="Molinux 7.0 «Cervantes»"
MOLINUX_BASE="Ubuntu 26.04 LTS (Resolute · GNOME 50)"
MOLINUX_EDITION="Edición Comunitaria Educativa (Tributo a Castilla-La Mancha)"
MOLINUX_MAINTAINER="oneypi (oypi)"
MOLINUX_LICENSE="GPL-3.0-or-later"
EOF

# Authentic OS Branding (like CachyOS/Mint over upstream base) + Fastfetch proto_b + GRUB distributor
cat > "$P/usr/lib/os-release" <<'EOF'
PRETTY_NAME="Molinux 7.0 «Cervantes»"
NAME="Molinux"
VERSION_ID="7.0"
VERSION="7.0 (Cervantes · Base Ubuntu 26.04 LTS)"
VERSION_CODENAME=resolute
ID=molinux
ID_LIKE="ubuntu debian"
HOME_URL="https://github.com/oypi/MoLinux"
SUPPORT_URL="https://github.com/oypi/MoLinux/issues"
BUG_REPORT_URL="https://github.com/oypi/MoLinux/issues"
PRIVACY_POLICY_URL="https://github.com/oypi/MoLinux/blob/main/LICENSE"
UBUNTU_CODENAME=resolute
LOGO=molinux-logo
EOF

cat > "$P/etc/lsb-release" <<'EOF'
DISTRIB_ID=Molinux
DISTRIB_RELEASE=7.0
DISTRIB_CODENAME=resolute
DISTRIB_DESCRIPTION="Molinux 7.0 «Cervantes»"
EOF

cat > "$P/etc/issue" <<'EOF'
Molinux 7.0 «Cervantes» (Base Ubuntu 26.04 LTS) \n \l

EOF
cp -f "$P/etc/issue" "$P/etc/issue.net"

cat > "$P/etc/dpkg/origins/molinux" <<'EOF'
Vendor: Molinux
Vendor-URL: https://github.com/oypi/MoLinux
Bugs: https://github.com/oypi/MoLinux/issues
Parent: Ubuntu
EOF
ln -sf molinux "$P/etc/dpkg/origins/default"

cat > "$P/etc/default/grub.d/90-molinux.cfg" <<'EOF'
GRUB_DISTRIBUTOR="Molinux 7.0 «Cervantes»"
EOF

cp -a "$SCRIPT_DIR/molinux-artwork-2026/fastfetch/config.jsonc" "$P/etc/xdg/fastfetch/config.jsonc"
cp -a "$SCRIPT_DIR/molinux-artwork-2026/fastfetch/config.jsonc" "$P/etc/skel/.config/fastfetch/config.jsonc"
cat > "$P/etc/skel/.config/neofetch/config.conf" <<'EOF'
image_backend="ascii"
image_source="/usr/share/molinux-artwork/fastfetch/molinux-ascii.txt"
ascii_colors=(1 7)
EOF

# Default browser MIME bindings: ensure Firefox handles all http/https/html (not Calibre!)
cat > "$P/etc/xdg/mimeapps.list" <<'EOF'
[Default Applications]
text/html=firefox.desktop;
application/xhtml+xml=firefox.desktop;
x-scheme-handler/http=firefox.desktop;
x-scheme-handler/https=firefox.desktop;
x-scheme-handler/about=firefox.desktop;
x-scheme-handler/unknown=firefox.desktop;
application/pdf=org.gnome.Papers.desktop;
EOF
cp -f "$P/etc/xdg/mimeapps.list" "$P/etc/skel/.config/mimeapps.list"

# AppArmor profile allowing WebKitGTK6 / bwrap userns inside molinux-webapp (like Firefox on Ubuntu 26.04)
cat > "$P/etc/apparmor.d/molinux-webapp" <<'EOF'
abi <abi/5.0>,
include <tunables/global>

profile molinux-webapp /usr/bin/molinux-webapp flags=(unconfined) {
  userns,
  include <abstractions/base>
}
EOF

cat > "$P/DEBIAN/preinst" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "install" ] || [ "$1" = "upgrade" ]; then
    for f in /usr/lib/os-release /etc/lsb-release /etc/issue /etc/issue.net /etc/dpkg/origins/default; do
        dpkg-divert --package molinux-desktop-2026 --add --rename --divert "${f}.ubuntu" "$f" || true
    done
fi
EOF
cat > "$P/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    for f in /usr/lib/os-release /etc/lsb-release /etc/issue /etc/issue.net /etc/dpkg/origins/default; do
        dpkg-divert --package molinux-desktop-2026 --remove --rename --divert "${f}.ubuntu" "$f" || true
    done
fi
EOF
chmod 0755 "$P/DEBIAN/preinst" "$P/DEBIAN/postrm"

cat > "$P/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
glib-compile-schemas /usr/share/glib-2.0/schemas || true
command -v dconf >/dev/null 2>&1 && dconf update || true
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database /usr/share/applications || true
command -v apparmor_parser >/dev/null 2>&1 && [ -f /etc/apparmor.d/molinux-webapp ] && apparmor_parser -r /etc/apparmor.d/molinux-webapp || true
EOF
chmod 0755 "$P/DEBIAN/postinst"
finish_pkg molinux-desktop-2026 all

# ------------------------------------------------------------------------------
# 8. molinux-educamosclm (all)
# ------------------------------------------------------------------------------
echo "=== Building molinux-educamosclm ==="
P="$(new_pkg molinux-educamosclm all "molinux-rust-apps, opensc-pkcs11, pcscd" "Integración oficial con EducamosCLM, Guía Local del Estudiante, Firefox y DNIe PKCS#11")"
mkdir -p "$P/etc/firefox/policies" "$P/usr/share/p11-kit/modules" "$P/usr/share/applications" "$P/usr/share/pixmaps"
cp -a "$SCRIPT_DIR/molinux-educamosclm/policies.json" "$P/etc/firefox/policies/policies.json"
cp -a "$SCRIPT_DIR/molinux-educamosclm/molinux-opensc.module" "$P/usr/share/p11-kit/modules/"
cp -a "$SCRIPT_DIR/molinux-educamosclm/desktop/"*.desktop "$P/usr/share/applications/"

cat > "$P/DEBIAN/preinst" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "install" ] || [ "$1" = "upgrade" ]; then
    dpkg-divert --package molinux-educamosclm --add --rename \
        --divert /etc/firefox/policies/policies.json.ubuntu /etc/firefox/policies/policies.json
fi
EOF
cat > "$P/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    dpkg-divert --package molinux-educamosclm --remove --rename \
        --divert /etc/firefox/policies/policies.json.ubuntu /etc/firefox/policies/policies.json || true
fi
EOF
chmod 0755 "$P/DEBIAN/preinst" "$P/DEBIAN/postrm"

finish_pkg molinux-educamosclm all

# ------------------------------------------------------------------------------
# 9. molinux-installer-artwork (all)
# ------------------------------------------------------------------------------
echo "=== Building molinux-installer-artwork ==="
P="$(new_pkg molinux-installer-artwork all "calamares" "Personalización del instalador gráfico Calamares para Molinux 7.0 «Cervantes»")"
mkdir -p "$P/etc/calamares/branding/molinux" "$P/etc/calamares/modules" "$P/usr/share/applications"
cp -a "$SCRIPT_DIR/molinux-installer-artwork/calamares/settings.conf" "$P/etc/calamares/"
cp -a "$SCRIPT_DIR/molinux-installer-artwork/calamares/modules/." "$P/etc/calamares/modules/"
cp -a "$SCRIPT_DIR/molinux-installer-artwork/calamares/branding/molinux/." "$P/etc/calamares/branding/molinux/"

python3 "$SCRIPT_DIR/molinux-artwork-2026/gen_welcome_artwork.py" \
    "$REPO_ROOT" \
    "/tmp/molinux_inst_slides_unused" \
    "$P/etc/calamares/branding/molinux/welcome.png"
rm -rf /tmp/molinux_inst_slides_unused
python3 "$SCRIPT_DIR/molinux-artwork-2026/gen_icons_and_art.py" \
    "$REPO_ROOT" \
    "$P/etc/calamares/branding/molinux/logo.png" \
    "$P/etc/calamares/branding/molinux/icon.png" \
    "-"

cat > "$P/usr/share/applications/install-molinux.desktop" <<'EOF'
[Desktop Entry]
Name=Instalar Molinux 7.0 «Cervantes»
Comment=Instalar Molinux 7.0 en el disco duro del equipo
Exec=pkexec calamares
Icon=/etc/calamares/branding/molinux/icon.png
Terminal=false
Type=Application
Categories=System;
EOF

finish_pkg molinux-installer-artwork all

echo "=== Built packages in $OUT_DIR ==="
ls -lh "$OUT_DIR"/*.deb
