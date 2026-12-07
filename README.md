# Molinux 7.0 «Cervantes» (Revival Comunitario 2026 · Ubuntu 26.04 LTS · GNOME 50)

[![Licencia GPL-3.0](https://img.shields.io/badge/Licencia-GPL--3.0-8f1a33)](./LICENSE)

Revival educativo comunitario e independiente de **Molinux**, preservando íntegramente el espíritu, fondos históricos, sonidos, manuales clásicos y créditos originales de Castilla-La Mancha (1.0–6.2 «Merlín»), renovado desde cero sobre **Ubuntu 26.04 LTS (`resolute`, 64 bits `amd64`)**, **GNOME 50 + Libadwaita + GDM3 + Yaru-red + Papirus**, aplicaciones nativas reescritas en **Rust** y **GTK 4**, gestión masiva de flotas escolares, endurecimiento anti-malware y tres manuales locales sin conexión.

> **Aviso Institucional y Licencia:** Proyecto comunitario de software libre (**[GPL-3.0](./LICENSE)**) mantenido de forma independiente por **oneypi (`oypi`)** sin afiliación, contrato ni respaldo oficial de la Junta de Comunidades de Castilla-La Mancha (JCCM). Se preservan con atribución los créditos de los autores históricos (2004–2011) y se enlaza únicamente al portal público de **EducamosCLM** (`https://educacion.castillalamancha.es/educamosclm`).

---

## Estructura del Repositorio

Consulta la guía técnica detallada en **[docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md)**.

```text
MoLinux/
├── ports/                  # Código fuente de aplicaciones portadas (Rust GTK 4, Python GTK 4, C, Java 21)
│   ├── molinux-rust/       # Workspace Cargo con 16 binarios nativos (flota, freeze, bienvenida, didácticos)
│   ├── tcos-ng/            # Gestión de aula TCOS migrada a Python 3 + GTK 4 + Libadwaita
│   ├── nanny-ng/           # Control parental nativo sobre nftables
│   ├── molinuxsync-ng/     # Sincronización PIM CalDAV/CardDAV
│   ├── c-ports/            # Dr. Geo 1.1.0 (Guile 3) y GtkMorph/Xmorph (+ tarballs en vendor/)
│   ├── java-ports/         # Lanzadores OpenJDK 21 / SWT GTK 4 para Sinadura DNIe y Hot Potatoes
│   └── crosswordbuilder-web/
├── packaging/              # Empaquetado Debian (build_debs.sh → 9 .deb versión 7.0.2604-1)
│   ├── molinux-desktop-2026/   # GNOME 50 gschema/dconf, dpkg-divert os-release/GRUB, fastfetch, hardening
│   ├── molinux-artwork-2026/   # Fondos CLM, Plymouth, GDM3, emblema molino y manuales HTML
│   ├── molinux-educamosclm/    # Políticas Firefox + OpenSC DNIe + accesos .desktop
│   └── molinux-installer-artwork/ # Branding y módulos del instalador Calamares
├── iso-builder/            # Construcción de ISO híbrida (build_iso.sh, grub.cfg, sign_release.sh, verify_release.sh)
├── assets/                 # Recursos históricos preservados, diccionarios, fondos CLM y créditos
├── docs/                   # ARCHITECTURE.md, CREDITS.md, FORENSIC_INVENTORY.md, RE_SPECS.md
└── .github/workflows/      # Integración continua Ubuntu 26.04 y atestación SLSA de .deb
```

---

## Arquitectura del Proyecto

### 1. Escritorio Moderno GNOME 50 + GDM3 + Identidad Propia (`packaging/molinux-desktop-2026/`, `packaging/molinux-artwork-2026/`)
- **Identidad real del sistema operativo:** `/usr/lib/os-release` (`ID=molinux`, `ID_LIKE="ubuntu debian"`, `VERSION_CODENAME=resolute`), `/etc/lsb-release`, `/etc/dpkg/origins/molinux` (`Parent: Ubuntu`) protegidos mediante `dpkg-divert`, `GRUB_DISTRIBUTOR="Molinux 7.0 «Cervantes»"` y perfil oficial **`fastfetch`** (`/etc/xdg/fastfetch/config.jsonc`) con arte ASCII/ANSI del molino manchego.
- **GNOME 50 + Yaru-red + Papirus** con modo claro por defecto, emblemas comunitarios de alto contraste (molino manchego blanco sobre carmesí / esmeralda) y **GDM3 Greeter** personalizado en `/usr/share/gdm/dconf/90-molinux-greeter`.
- **Cuatro carpetas organizadas en App Grid (`dconf`):** *Educación y Ciencia*, *Robótica y Digitalización*, *Aula y Administración TIC* y *Molinux Clásico*.
- **Repositorios populares nativos:** Ubuntu `main/restricted/universe/multiverse`, repositorio APT oficial de **Mozilla (`packages.mozilla.org`, Firefox nativo `.deb` sin Snap)** y **Flathub** (`flatpak` + `gnome-software-plugin-flatpak`).

### 2. Aplicaciones Clásicas Porteadas (Rust GTK 4 / Libadwaita · C amd64 · Python GTK 4 · Java 21)
- **`ports/molinux-rust/` (16 binarios nativos):** `i2e`, `i2e-cli`, `geg`, `gtkgraph`, `leibnitz`, `gonvert`, `kard`, `uda-welcome`, `about-molinux`, `mount-systray`, `molinux-webapp`, `molinux-rescue`, `molinux-freeze`, `molinux-freeze-ctl`, `molinux-fleet`, `molinux-fleet-ctl`.
- **`ports/tcos-ng/`, `ports/nanny-ng/`, `ports/molinuxsync-ng/`:** Suite de aula TCOS (XML-RPC + PXE + WoL + HTTP local), control parental nativo sobre **`nftables`** y sincronización CalDAV/CardDAV migrados a **GTK 4 + Libadwaita**.
- **`ports/c-ports/` y `ports/java-ports/`:** `drgeo` 1.1.0 + Guile 3.0, `gtkmorph`/`xmorph` (`libfftw3`) y Java Hot Potatoes + Sinadura PDF (OpenJDK 21 + SWT GTK 4).

### 3. Administración Masiva, Seguridad Escolar y Docente
- **Molinux Fleet (`molinux-fleet` / `molinux-fleet-ctl`):**
  - Perfiles **Wi-Fi 802.1X PEAP / WPA-PSK** (`.nmconnection` atómico `0600` + `nmcli reload`).
  - Políticas **MAC persistente / aleatoria / fija** (`systemd.link` e `ip link`).
  - **Renombrado post-clonado por CSV `MAC;Hostname;Aula`** sincronizando automáticamente `/etc/hosts` al arranque (`molinux-fleet-provision.service`) + exportación directa de inventario **Ansible**.
  - **Diagnóstico de Centro (`diagnose`)**, bloqueo estricto USB opcional, bloqueo de consola para exámenes y escáner **ClamAV** bajo demanda.
- **Protecciones Anti-Malware y Anti-Sabotaje Escolar:**
  - `sysctl` endurecido (`kptr_restrict=2`, `dmesg_restrict=1`, `unprivileged_bpf_disabled=1`, `yama.ptrace_scope=2`).
  - Montaje USB seguro `nosuid,nodev,noexec` (`/etc/udisks2/mount_options.conf`).
  - Reglas **Polkit** bloqueando modificación de red de centro, discos internos o reloj por cuentas de alumnado sin privilegios `sudo`.
  - Cortafuegos **UFW**, **AppArmor**, **Firejail** y parches automáticos con `unattended-upgrades`.
- **Modo Protegido Amnésico (`molinux-freeze`):** Herramienta opcional y desactivada por defecto con autenticación **PBKDF2-HMAC-SHA256**, OverlayFS en `initramfs`, contador de mantenimiento y **particiones persistentes por UUID / carpetas excluidas**.
- **Suite Docente, PDI, Electricidad/3D y STEM:** **OpenBoard** (Pizarra Digital), **VokoscreenNG**, **PDF Arranger**, **GCompris**, **Stellarium**, **SimulIDE** + **Logisim** + **TkGate** (simulación eléctrica/electrónica en tiempo real), **KiCad**, **Blender 5**, **LibreCAD**, **Sweet Home 3D**, **Step** (simulador física), **Kalzium** + **Avogadro** + **BKChem**, **wxMaxima** + **GNU Octave**, **KGeography**, **Thonny**, **Arduino IDE**, **Fritzing**, **OpenSCAD**, **QElectroTech**, **GIMP 3**, **Krita**, **Inkscape**, **Kdenlive**, **Scribus**, **MuseScore 3**, **LMMS**, **Calibre**, **GeoGebra**, **Audacity**, **VLC**, **TuxPaint**, **TuxMath**, LibreOffice + **DNIe / OpenSC PKCS#11**.
- **Fondos de pantalla propios de Castilla-La Mancha (libres):** 5 nuevos fondos en 1080p (Consuegra, Campo de Criptana, Toledo, Casas Colgadas de Cuenca y Lagunas de Ruidera con atribución Wikimedia Commons `PD`/`CC0`/`CC BY`) manteniendo íntegros todos los fondos históricos de Molinux 2005–2011.
- **Tres Manuales Offline (`/usr/share/molinux-docs/html/`):** *Guía del Alumnado*, *Manual del Profesorado (PDI + DNIe/FNMT/AutoFirma)* y *Manual de Dirección y TIC (Flota, Seguridad y Modo Protegido)*.

---

## ¿Por qué GNU/Linux y Software Libre en los Centros Educativos?

Adoptar una distribución educativa basada en GNU/Linux y software libre como **Molinux 7.0 «Cervantes»** frente a sistemas operativos y aplicaciones propietarias responde a razones económicas, técnicas y pedagógicas concretas:

### 1. Ventajas Económicas Reales para Colegios, Institutos y Familias
- **Coste cero en licencias por equipo (escalabilidad total):** Instalar software libre en 20 ordenadores de un aula o en 600 portátiles de un instituto cuesta **0 € en licencias** de sistema operativo, ofimática (**LibreOffice**), retoque y vectorial (**GIMP / Krita / Inkscape**), diseño 3D y CAD (**Blender / LibreCAD / Sweet Home 3D**), simulación eléctrica/electrónica (**SimulIDE / Logisim / KiCad**), pizarra digital (**OpenBoard**), consola de aula (**TCOS-NG**) o protección amnésica (**`molinux-freeze`**). El presupuesto público del centro se destina a equipamiento físico, redes y formación docente, no a alquileres recurrentes de software.
- **Cero obsolescencia artificial y mayor vida útil del hardware:** A diferencia de sistemas propietarios que dejan atrás equipos perfectamente válidos mediante requisitos de hardware impuestos o consumo creciente en segundo plano, Ubuntu 26.04 + utilidades nativas en **Rust** mantienen un consumo contenido que permite reutilizar portátiles escolares durante muchos años más.
- **Mantenimiento centralizado sin suscripciones:** Con **`molinux-fleet`** y **Ansible**, un coordinador TIC automatiza perfiles Wi-Fi 802.1X, renombrado por MAC, inventario y actualizaciones sin pagar licencias anuales de consolas MDM propietarias.

### 2. Limitaciones del Software Propietario en el Ámbito Escolar
- **Dependencia del proveedor (*vendor lock-in*) y costes ocultos:** Muchas licencias «educativas» gratuitas de primer año se convierten en suscripciones obligatorias o dejan documentos en formatos cerrados que atan al centro y a los alumnos a pagar en el futuro.
- **Brecha de equidad entre aula y hogar:** Cuando un instituto enseña electrónica, 3D, CAD o ofimática con software comercial de pago, el alumno no puede instalar legalmente esa misma herramienta en su ordenador personal sin asumir el coste o recurrir a descargas inseguras. Con **SimulIDE**, **Blender**, **KiCad**, **Thonny**, **GeoGebra** o **LibreOffice**, todo estudiante puede descargar y usar exactamente el mismo entorno en casa de forma legal y gratuita.
- **Telemetría, opacidad y menor control de privacidad:** Los sistemas cerrados recopilan telemetría difícil de auditar, muestran publicidad integrada en menús o fuerzan cuentas en la nube comerciales poco adecuadas para menores. En software libre el código fuente y las conexiones de red son 100% auditables.
- **Seguridad por oscuridad vs. endurecimiento real:** Un sistema escolar cerrado depende del fabricante para parches mientras lidia con ejecutables arbitrarios en USB. Aquí el centro controla directamente reglas `sysctl`, `Polkit`, montaje USB `noexec`, cortafuegos `ufw`, `AppArmor` y restauración amnésica.

### 3. La Opción Correcta Pedagógica y Tecnológicamente
- **Aprender tecnología real, no solo botones de una marca:** Enseñar conceptos universales (lógica digital, circuitos en **SimulIDE**, Python en **Thonny**, geometría en **Dr. Geo / GeoGebra**, Linux y redes) forma alumnado adaptable a cualquier entorno profesional.
- **Soberanía digital educativa:** El repositorio completo, los paquetes `.deb` y las sumas de verificación permiten al centro auditar, adaptar y reconstruir exactamente su propio sistema sin depender de decisiones comerciales externas.

---

## Reproducción, Verificación y Releases Firmadas

```bash
# 1. Compilar los 16 binarios Rust (GTK 4 + Libadwaita, 0 warnings)
cd ports/molinux-rust
cargo test --workspace && cargo build --release --workspace

# 2. Empaquetar los 9 .deb (versión 7.0.2604-1)
cd ../..
bash packaging/build_debs.sh /tmp/molinux_debs

# 3. Construir la ISO arrancable amd64 (Ubuntu 26.04 LTS Resolute + GNOME 50)
sudo CLEAN_ROOTFS=1 DEBS_DIR=/tmp/molinux_debs bash iso-builder/build_iso.sh Molinux_7.0_Cervantes_Edu_amd64.iso

# 4. Generar hashes SHA256/SHA512, manifiesto de paquetes y firma criptográfica (GPG/SSH)
bash iso-builder/sign_release.sh Molinux_7.0_Cervantes_Edu_amd64.iso /tmp/molinux_debs ./release_artifacts

# 5. Verificar una release descargada (integridad + firma + origen)
bash iso-builder/verify_release.sh ./release_artifacts
```

## Créditos Históricos y Autoría

- **Revival 2026 y Mantenimiento (GPL-3.0):** `oneypi (oypi)` (proyecto comunitario independiente · [github.com/oypi/MoLinux](https://github.com/oypi/MoLinux)).
- **Autores originales Molinux (2004–2011):** David Gil, Miguel Ángel Durán, José Emiliano Gómez, Rodrigo García de Blas Díaz, Julio Gómez Belmonte, Emilio Jiménez, Ángel Alonso, Fernando Sancho, Álvaro Sánchez, Mario Izquierdo (`TCOS`) y colaboradores de *UDA / Guadalinex* y *Hispafuentes*.
