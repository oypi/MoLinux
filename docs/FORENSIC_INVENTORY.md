# Inventario Forense Completo — Molinux 6.2 Edu («Merlín»)

> Auditoría directa sobre `Molinux_6.2edu_Merlin.iso` (`2011-01-12`, Ubuntu 10.10 *Maverick Meerkat* `i386`, kernel `2.6.35-24-generic`), incluyendo SquashFS (`231,216` entradas) y `casper/initrd.gz`.

---

## 1. Metadatos e Imagen de Arranque (ISO + Casper + Rescate)

- **Identificador `.disk/info`:** `Molinux 6.2 (Educativa) - Release i386 (20110112)`
- **Tamaño del sistema de archivos descomprimido (`casper/filesystem.size`):** `2,201,853,952` bytes (~2.05 GiB)
- **Total de paquetes instalados:** `1,865` (`117` paquetes propios `molinux`/`umolinux`/`uda`, además de `tcos*`, `ceslcam-doc`, `mount-systray`, `jdownloader`).
- **Línea de arranque (`isolinux/isolinux.cfg`):**
  - Fondo GFXBOOT (`bootlogo` / color `0xB6875A`) con textos traducidos originales (`isolinux/*.txt`).
  - Etiquetas: `live` (`preseed/ubuntu.seed boot=casper maybe-ubiquity quiet splash --`), `xforcevesa`, `check`, `memtest`.
- **Partición y entorno de Rescate oculto (`casper/initrd.gz`):**
  - El `initrd` contiene un segundo sistema vivo autónomo (`initramfs.rescate` de ~51.9 MB + `bzImage`) equipado con `Xorg`, `FVWM`, `Xdialog`, `/etc/fondo.png` y `/bin/inicio` (255 líneas).
  - `/bin/inicio` monta la partición de rescate con `/rescue/squash/rescate.squashfs`, exige confirmación literal (`"Estoy seguro de lo que voy a hacer"`), permite elegir si conservar `/home` (`cpshome`) o restaurar también `/home` (`cpchome`), reinyecta `/rescue/config/*` (`fstab`, `gdm.conf`, `xorg.conf`, `shadow`, `passwd`, `group`, `interfaces`, `sources.list`, `hosts`), añade `%admin ALL=(ALL) ALL`, regenera locales `es_ES.UTF-8` y reinstala GRUB.

---

## 2. Qué Se Crea para Cada Usuario (`/etc/skel` + `casper-bottom` + `ubiquity`)

### Archivos exactos en `/etc/skel` (preservados en `assets/skel/`)
- `.bash_logout`, `.bashrc`, `.profile`
- `.config/autostart/uda-welcome.desktop` -> ejecuta `/usr/share/uda-welcome/frontend/uda-welcome.py` en el primer inicio de sesión (si el usuario desmarca `"Volver a mostrar este mensaje"`, el asistente borra este fichero autostart).
- `.config/autostart/tomboy.desktop` -> lanza Tomboy con notas de bienvenida pre-pobladas.
- `.tomboy/*.note` -> notas iniciales preservadas en `assets/skel/.tomboy/`.
- `templates/`:
  - `Documento de texto.odt`
  - `Hoja de cálculo.ods`
  - `Presentación.odp`
- `Escritorio/Documentos sobre Software Libre/` (enlaces simbólicos originales a `/usr/share/ceslcam-doc/`):
  - `Ventajas.pdf` -> `ventajas.pdf`
  - `curso_online_Molinux.pdf` -> `curso_online_Molinux.pdf`
  - `plataforma_teleformacion_ceslcam.pdf` -> `plataforma_teleformacion_ceslcam.pdf`

### Hooks Live (`casper-bottom/*`) e Instalador (`ubiquity`)
- `casper/initrd` y hooks `casper-bottom`: crean el usuario live sin contraseña con autologin GDM, copian el acceso directo del instalador al escritorio, configuran `es_ES.UTF-8` y distribución de teclado española.
- **Slideshow de Ubiquity (`/usr/share/ubiquity-slideshow/`):** contenedor `700x420` con diapositivas personalizadas (`molinux.html`, `welcome.html`, `link/general.css`, `directory.js`, iconos y logotipos JCCM). Conservado íntegro en `assets/installer/`.

---

## 3. Identidad Visual, Paneles y Menús XDG

### Temas y Arte (`assets/`)
- **Temas GTK2 / Metacity:** `Molino` (acento burdeos/granate manchego `#B81D3A` / `#7C1427`) y `New Wave`.
- **Iconos y Cursores:** `Molino`, `gnome-wine` (los 10 enlaces de `start-here` y `distributor-logo` se han normalizado como ficheros reales en `assets/icons/gnome-wine/`), `Obsidian` (tema de cursores).
- **Fondos de pantalla (`wallpapers/`):** colección íntegra de más de 40 fondos históricos de Castilla-La Mancha y Molinux.
- **Inicio de sesión / Arranque / Ofimática:** `gdm-molino`, `plymouth-molinux` (`molinux-merlin`), `openoffice/openintro_molinux.bmp`.
- **Página de inicio del navegador (`/usr/share/molinux-artwork/home/index.html`):** maquetada en tarjetas temáticas con enlaces a Molinux, CESLCAM, e-Learning, Foros, Recetas (`ghelp:///usr/share/gnome/help/recipes/C/recipes.xml`), Módulos y Manual de Usuario.

### Disposición de Paneles (`05_panel-default-setup.entries`)
- **Panel superior (`24px`):** `menu_bar` + lanzadores directos (`openoffice`, navegador, `gcc`/`editor`, ayuda `yelp`) a la izquierda; `clock`, `notification_area`, `indicator_applet` y `fast_user_switch` a la derecha.
- **Panel inferior (`24px`):** `show_desktop_button`, `window_list`, `workspace_switcher` y `trashapplet`.

### Jerarquía de Menús Educativos (`/etc/xdg/menus/`)
- `applications-edu.menu`:
  - **Educación Infantil** (`Edu-infantil`)
  - **Educación Primaria** (`Edu-primaria`)
  - **Educación Secundaria**:
    - *Socio-Lingüístico* (`Edu-lengua`)
    - *Científico-Tecnológico* (`Edu-tecno`)
    - *Expresión Audio-Visual* (`Edu-audiovi`)
  - **Juegos Educativos** (`Edu-juegos`)
- `settings-molinux.menu`: submenú **Molinux** dentro de *Sistema*.

---

## 4. Desviaciones (`dpkg-divert`), `/etc/apt` y Licenciamiento

- `etc/lsb-release`: `DISTRIB_ID=Molinux`, `DISTRIB_RELEASE=6.2`, `DISTRIB_CODENAME=merlin`.
- `etc/apt/sources.list` original: apuntaba a `http://repositorios.molinux.info/molinux` (`merlin`, `merlin-seguridad`, `merlin-updates` — `main restricted uda`).
- `ubiquity` y configuraciones GDM/Plymouth utilizaban `dpkg-divert` y scripts `postinst` para reemplazar marcas Ubuntu por Molinux sin colisiones con paquetes padre.
