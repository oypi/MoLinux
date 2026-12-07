# Créditos Históricos, Institucionales y de Autoría — Molinux 6.2 Edu («Merlín») & Revival 2026

> Este documento preserva íntegramente los créditos institucionales, autores originales, mantenedores y colaboradores identificados directamente en la ISO original de **Molinux 6.2 (Educativa) — «Merlín» (i386, 20110112)** (`/usr/share/gnome/help/about-molinux/C/about-molinux.xml`, `/usr/share/molinux-docs/C/libs/global.ent`, `/var/lib/dpkg/status` y `/usr/share/doc/*/copyright`), junto a su restauración tecnológica sobre Ubuntu 26.04 LTS (`amd64`).

---

## 1. Identidad Institucional Histórica (Castilla-La Mancha)

- **Junta de Comunidades de Castilla-La Mancha (JCCM)** — Impulso institucional del Proyecto Molinux, administración pública titular de los derechos de autor de los componentes propios (`Copyright © 2009 JCCM`, `Junta de Comunidades de Castilla-La Mancha`).
- **CESLCAM — Centro de Excelencia de Software Libre de Castilla-La Mancha** — Desarrollo, coordinación técnica y plataforma formativa e-Learning asociada (`molinuxsync`, documentación y soporte comunitario).
- **Proyecto UDA / Junta de Andalucía (Guadalinex)** — Infraestructura compartida y utilidades derivadas en el ecosistema educativo (`uda-welcome`, `mount-systray`, `nanny`, base de `ubiquity` / `tcosconfig.glade`).
- **Comunidad Molinux y Equipo Técnico Hispafuentes** — Pruebas beta, empaquetado inicial y mantenimiento de paquetes `molinux` / `umolinux`.

---

## 2. Equipo Original de Molinux (`about-molinux.xml` y Changelogs Debian)

### Equipo de desarrollo (era Merlín / 6.2 Edu)
- **David Gil** (`dgil@molinux.info`) — Empaquetado y desarrollo principal (`i2e`, `gtkgraph`, `gonvert`, `kard`, `leibnitz`, `sunclock`, metapaquetes `molinux`).
- **Miguel Ángel Durán** (`maduran@molinux.info`) — Empaquetado y desarrollo (`drgeo`, infraestructura).
- **José Emiliano Gómez** (`jegomez@molinux.info`) — Empaquetado y mantenimiento (`kard`, `sunclock`, `molinux-docs`).
- **Rodrigo García de Blas Díaz** (`rgarcia@molinux.info`) — Empaquetado y actualización integral a *Molinux 6.2 Edu Merlín* (`cuyo`, `geg`, `gonvert`, `i2e`, `javahotpot`, `kard`, `leibnitz`, `nanny`, `sunclock`, `uda-welcome`).

### Desarrolladores anteriores de Molinux
- **Julio Gómez Belmonte** (`julio@molinux.info`)
- **Emilio Jiménez** (`ejimenez@molinux.info`) — Autoría de documentación (`molinux-docs`).
- **Ángel Alonso** (`aalonso@molinux.info`) — Empaquetado inicial (`leibnitz`, entre otros).
- **Fernando Sancho** (`fsancho@molinux.info`) — Empaquetado inicial (`kard`).
- **Álvaro Sánchez** (`asanchez@molinux.info`)

### Pruebas y comunidad (`Betatesters`)
- **Equipo técnico Hispafuentes**
- **Comunidad Molinux**

---

## 3. Autores y Mantenedores por Proyecto Integrado en Molinux 6.2 Edu

| Componente / Paquete | Versión original | Autor(es) y mantenedores documentados en la ISO | Licencia original |
|---|---|---|---|
| **MolinuxSync (`molinuxsync`)** | `1.1.2-2` | CESLCAM / JCCM, **David Castellanos Serrano** (`davidcaste@gmail.com`), **Frederik Elwert** (upstream base), **Francisco Manuel García Claramonte** (`francisco@debian.org`) | GPLv3 |
| **Suite TCOS (`tcos`, `tcos-core`, `tcosconfig`, `tcos-configurator`, `tcosmonitor`, `initramfs-tools-tcos`)** | `0.89.67.1maverick1` / `0.2.41maverick1` / `0.3.23.1maverick1` / `1.18maverick1` | **Mario Izquierdo (mariodebian)** (`mariodebian@gmail.com`, `Thinetic Systems SLNE`, proyecto *MaX / TCOS*); módulos integrados: **Oliver Grawert** (`Student-Control-Center`), **Marc Balmer** (`WakeOnLan`), **Gustavo J. A. M. Carneiro** (`htmltextview`); interfaz glade basada en **Javier Carranza** y **Juanje Ojeda Croissier** (*Guadalinex / Ubiquity*, Canonical Ltd.) | GPLv2+ / LGPL |
| **Leibnitz** | `1.2.0-1umolinux6` | **John Lindal** (*New Planet Software*, inspirado en *Milo* de **Ron Avitzur**); empaquetado Molinux por **Álvaro Alonso** y **Rodrigo García de Blas Díaz** | Licencia NPS (ver reconstrucción limpia en Rust para 64-bit) |
| **i2e** (Diccionario Inglés↔Español) | `0.5.1-2umolinux4` | **Alfredo Casademunt** (`darkd@nexo.es`), **Javier Fernández-Sanguino Peña** (`jfs@computer.org`); Molinux: **David Gil**, **Rodrigo García de Blas Díaz** | GPL |
| **geg** (GTK Equation Grapher) | `1.0.2-6umolinux2` | **David Bryant**, mantenedor Debian **Frederic Peters** (`fpeters@debian.org`), traducción FR **Georges Khaznadar**, **Luke Yelavich**; Molinux: **Rodrigo García de Blas Díaz** | GPL |
| **GtkGraph** | `0.6.2-4umolinux8` | **Aaron Lehmann** (`aaronl@vitelus.com`), **Tony Mancill** (`tmancill@debian.org`); Molinux: **David Gil**, **Rodrigo García de Blas Díaz** | GPL |
| **gonvert** | `0.2.25-umolinux1` | **Phillip Compton** (`pcompton@proteinmedia.com`); Molinux: `educa`, **David Gil**, **Rodrigo García de Blas Díaz** | GPLv2 |
| **Kard** | `0.1-1umolinux6` | Proyecto KDE-Edu / autores originales de Kard; Molinux: **Fernando Sancho**, **David Gil**, **José Emiliano Gómez**, **Rodrigo García de Blas Díaz** | GPLv2+ |
| **Dr. Geo (`drgeo`)** | `1.1.0-6molinux1` | **Hilaire Fernandes** (`hilaire@ofset.org`, *OFSET*); Debian: **Francisco Manuel García Claramonte**; Molinux: **Miguel Ángel Durán** | GPLv2+ |
| **GtkMorph / Xmorph** | `1:20090926` | **Michael J. Gourlay** (`xmorph`/`morph`) y **Andrea C. G. Mennucci** (`gtkmorph`, `debian@Tonelli.sns.it`) | GPLv2+ |
| **Sunclock** | `3.56-6umolinux4` | **John Mackin**, **Jean-Pierre Demailly** (`demailly@fourier.ujf-grenoble.fr`), **Roland Rosenfeld**; Molinux: **David Gil**, **José Emiliano Gómez**, **Rodrigo García de Blas Díaz** | GPL |
| **Cuyo** | `2.~-1.1.brl3-1umolinux1` | **Immanuel Halupczok**, **Mark Weyer**, **Bernhard R. Link**, **Arne Heizmann**, **Peter Hrenka**, niveles por Daniela Lipps, Bernhard Seckinger, Simon Huggenberger; Ubuntu: **Angel Abad**; Molinux: **Rodrigo García de Blas Díaz** | GPLv2+ |
| **Sinadura (`sinaduraDesktop`)** | `2.1.0-standard` | **zylk.net / ESLE** (y dependencias **iText**, **BouncyCastle**, **Eclipse SWT/JFace**); integración Molinux sinadura | GPLv2 |
| **Java Hot Potatoes (`javahotpot`)** | `6.1.0.2-molinux2` | **Half-Baked Software** (Universidad de Victoria); empaquetado Debian: **Juan Sanguino González** (`Extremadura`); MaX: **Mario Izquierdo**; Molinux: **Rodrigo García de Blas Díaz** | Licencia Hot Potatoes (gratuito para uso educativo sin ánimo de lucro) |
| **CrosswordBuilder** | `2.16+molinux4` | **Charles B. Cossé** (`ccosse@gmail.com`, *Asymptopia Software*), traducción pt-BR **Jorge Barros de Abreu** | GPL |
| **Nanny** | `2.29.4-0umolinux1` | **Junta de Andalucía** (`Roberto Majadas`, `César García Tapia`, `Luis de Bethencourt`, `Pablo Vieytes`); Ubuntu: **Stéphane Graber**, **Jonathan Carter**; Molinux: **Rodrigo García de Blas Díaz** | GPLv2+ |
| **mount-systray** | `0.4-1guada2` | **Junta de Andalucía** (**Roberto Majadas**, **Álvaro Peña**, **Alfredo Matas**) | GPLv2+ |
| **Molinux Docs (`molinux-docs` / `recipes`)** | `6.2` | **Emilio Jiménez**, **Francisco Serrador**, más autores base de documentación Ubuntu/GNOME (`global.ent`: Christoph Haas, Alexander Poslavsky, Alan Hood, Johnathon Hornbeck, Nick Loeve, Gordon Ingram, Sean Wheller, Enrico Zini, Kevin Muligan, Ari Torhamo, Jeff Schering, Corey Burger, Niel Tallim) | CC BY-SA 2.0 / GFDL |

---

## 4. Restauración 2026 («Revival / Restomod»)

- **Reconstrucción moderna (2026):** Portabilidad integral a arquitectura **amd64**, reescritura de utilidades heredadas en **Rust + GTK4/Cairo/GStreamer/WebKitGTK6**, modernización del stack Python 3 + GTK3/4 (`TCOS`, `MolinuxSync`, `Nanny`), integración directa con **EducamosCLM** (JCCM Consejería de Educación) y soporte DNIe actualizado sobre **Ubuntu 26.04 LTS**, manteniendo íntegramente la obra gráfica, fondos de pantalla, identidad cultural manchega y los créditos originales.
