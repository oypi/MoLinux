# Arquitectura Técnica de Molinux 7.0 «Cervantes»

Guía rápida para orientarse por el repositorio y entender cómo se construyen los puertos de software, los 9 paquetes `.deb` y la imagen ISO arrancable `amd64`.

---

## Flujo de Compilación de Extremo a Extremo

```text
ports/ (código fuente Rust, Python GTK 4, C amd64, Java 21, web)
   │
   ▼
packaging/build_debs.sh  ──►  9 paquetes .deb (versión 7.0.2604-1)
   │                             ├── molinux-rust-apps
   │                             ├── molinux-edu-c-ports
   │                             ├── molinux-edu-java-ports
   │                             ├── molinux-tcos-ng
   │                             ├── molinux-sync-nanny
   │                             ├── molinux-artwork-2026
   │                             ├── molinux-desktop-2026
   │                             ├── molinux-educamosclm
   │                             └── molinux-installer-artwork
   ▼
iso-builder/build_iso.sh ──►  debootstrap (Ubuntu 26.04 LTS resolute)
   │                          + APT Mozilla Firefox (.deb) + Flathub + Suite STEM
   │                          + dpkg -i / apt-get install 9 .deb locales
   │                          + casper + GDM3 + SquashFS (xz -Xbcj x86 < 4 GiB)
   │                          + grub-mkrescue (UEFI + BIOS)
   ▼
iso-builder/sign_release.sh ─► SHA256SUMS, SHA512SUMS, BUILD_PROVENANCE.json,
                               filesystem.manifest, firmas GPG/SSH (opcionales)
```

---

## Mapa de Directorios

### 1. `ports/` — Código Fuente Modernizado
- `ports/molinux-rust/`: Workspace Cargo con **16 binarios nativos** GTK 4 / Libadwaita (`about-molinux`, `geg`, `gonvert`, `gtkgraph`, `i2e`, `i2e-cli`, `kard`, `leibnitz`, `molinux-fleet`, `molinux-fleet-ctl`, `molinux-freeze`, `molinux-freeze-ctl`, `molinux-rescue`, `molinux-webapp`, `mount-systray`, `uda-welcome`).
- `ports/tcos-ng/`: Suite de control de aula (XML-RPC + PXE + WoL + tray/agente alumno) migrada a Python 3 + GTK 4 + Libadwaita.
- `ports/nanny-ng/`: Control parental y bloqueo de horarios mediante `nftables` nativo y GUI GTK 4.
- `ports/molinuxsync-ng/`: Cliente CalDAV/CardDAV sobre GTK 4 y SyncEvolution.
- `ports/c-ports/`: Puertos nativos `amd64` de **Dr. Geo 1.1.0** (con `libglade2` estática + shim Guile 3.0) y **Xmorph / GtkMorph** (`ports/c-ports/vendor/` guarda los tarballs GPL/LGPL originales).
- `ports/java-ports/` y `ports/crosswordbuilder-web/`: Lanzadores **OpenJDK 21 + SWT GTK 4** para Sinadura (firma PDF DNIe/FNMT) y Java Hot Potatoes, más la versión web offline de CrossWord Builder.

### 2. `packaging/` — Empaquetado Debian e Identidad del Sistema
- `packaging/build_debs.sh`: Script único que genera los `.deb` listos para instalar.
- `packaging/molinux-desktop-2026/`:
  - `90_molinux-desktop.gschema.override`: Configuración GNOME 50 (`Yaru-red`, `Papirus`, dock limpio, fondo por defecto `cervantes-01-consuegra.jpg`, carpetas del App Grid vía `dconf`).
  - Identidad real protegida con **`dpkg-divert`** (para que futuras actualizaciones de `base-files` nunca sobrescriban Molinux): `/usr/lib/os-release` (`ID=molinux`, `ID_LIKE="ubuntu debian"`, `VERSION_CODENAME=resolute`), `/etc/lsb-release`, `/etc/issue`, `/etc/dpkg/origins/molinux` (`Parent: Ubuntu`) y `/etc/default/grub.d/90-molinux.cfg` (`GRUB_DISTRIBUTOR`).
  - Endurecimiento escolar (`/etc/sysctl.d/90-molinux-hardening.conf`, `/etc/udisks2/mount_options.conf` `noexec`, reglas Polkit, `unattended-upgrades`).
- `packaging/molinux-artwork-2026/`: Fondos de CLM, tema Plymouth, GDM3 Greeter (`90-molinux-greeter`), emblema SVG/PNG del molino (`molino_heraldico.svg`), arte ASCII/ANSI para `fastfetch` (`fastfetch/`) y generador de los 3 manuales HTML (`render_docs.py`).
- `packaging/molinux-educamosclm/`: Políticas de Firefox (Marcadores e inicio local + PKCS#11 DNIe OpenSC) y accesos `.desktop` a EducamosCLM y manuales.
- `packaging/molinux-installer-artwork/`: Configuración y branding de **Calamares** (`bootloaderEntryName: "Molinux 7.0 Cervantes"`, `efiBootloaderId: "molinux"`).

### 3. `iso-builder/` — Ensamblado de ISO, Verificación y Proveniencia
- `build_iso.sh`: Construye la raíz `Ubuntu 26.04 LTS (resolute)`, instala paquetes GNOME/educativos/STEM/seguridad + los 9 `.deb` de Molinux, empaqueta `filesystem.squashfs` (`xz -Xbcj x86` por debajo de 4 GiB) y genera la ISO híbrida BIOS+UEFI.
- `grub.cfg` y `molinux.seed`: Menú GRUB en español (Live/Instalación, Modo gráfico seguro, Rescate Molinux, Integrity Check) y preseed de teclado/idioma `es_ES.UTF-8`.
- `sign_release.sh` y `verify_release.sh`: Calculan `SHA256SUMS`, `SHA512SUMS`, `filesystem.manifest`, `molinux_debs.sha256` y `BUILD_PROVENANCE.json` ligado al commit exacto de Git (`HEAD`), listos para firma separada GPG/SSH y verificación offline.

### 4. `assets/` y `docs/`
- `assets/`: Recursos históricos rescatados de Molinux 1.0–6.2 (fondos clásicos + 5 nuevos de CLM con atribuciones en `CREDITOS_FONDOS_2026.txt`, diccionario `i2e`, unidades `gonvert`, vídeo/datos de `uda-welcome`, plantillas y temas históricos opcionales).
- `docs/`: `ARCHITECTURE.md` (este documento), `CREDITS.md`, `FORENSIC_INVENTORY.md` y `RE_SPECS.md`.
- `.github/workflows/verify-and-attest.yml`: Compila tests Rust/Python, puertos C y paquetes `.deb` abiertos en contenedor Ubuntu 26.04 con `actions/attest-build-provenance`.
