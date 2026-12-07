# Especificaciones de Ingeniería Inversa y Arquitectura de Portado (`RE_SPECS`)

> Especificación técnica derivada directamente de la decompilación con Ghidra 12.1.2 (`i2e.c`, `geg.c`, `kard.c`, `gtkgraph.c`, `leibnitz_app.c`), desempaquetado IzPack + CFR (`sinadura`, `hotpot6`), análisis ELF/strings e inspección de código Python/HTML/JS original.

---

## 1. Mapa de Decisiones: Qué Se Reescribe en Rust vs Qué Se Portea en su Stack Original

| Programa original | Arquitectura original | Estrategia Revival 2026 | Binario / Paquete destino |
|---|---|---|---|
| **i2e** + `i2e-cli` | ELF32 C + GTK+ 1.2 | **Reescritura limpia en Rust (`gtk4`)** | `ports/molinux-rust/crates/i2e-rs` (`i2e`, `i2e-cli`) |
| **geg** | ELF32 C + GTK+ 1.2 + parser flex/yacc | **Reescritura limpia en Rust (`gtk4` + Cairo)** | `ports/molinux-rust/crates/geg-rs` (`geg`) |
| **gtkgraph** | ELF32 C + GTK+ 1.2 + `gdk_imlib` + parser | **Reescritura limpia en Rust (`gtk4` + Cairo + SVG/PNG)** | `ports/molinux-rust/crates/gtkgraph-rs` (`gtkgraph`) |
| **kard** | ELF32 C++ + KDE3/Qt3 | **Reescritura limpia en Rust (`gtk4`)** | `ports/molinux-rust/crates/kard-rs` (`kard`) |
| **leibnitz** | ELF32 C++ + JX 2.1.2 + `libstdc++-libc6.2-2.so.3` | **Reescritura limpia en Rust (`gtk4` + Cairo + complejo + bases + plotter)** | `ports/molinux-rust/crates/leibnitz-rs` (`leibnitz`) |
| **gonvert** | Python 2 + PyGTK2 + Glade (`51` cat., `981` unid.) | **Reescritura limpia en Rust (`gtk4` + `assets/apps/gonvert/gonvert_units.json`)** | `ports/molinux-rust/crates/gonvert-rs` (`gonvert`) |
| **uda-welcome** | Python 2 + PyGTK2 + Glade + `pygst 0.10` | **Reescritura en Rust (`gtk4` + GStreamer)** | `ports/molinux-rust/crates/uda-welcome-rs` (`uda-welcome`) |
| **about-molinux** | `yelp` DocBook XML | **Aplicación nativa Rust (`gtk4` + `libadwaita`)** | `ports/molinux-rust/crates/molinux-about-rs` (`about-molinux`) |
| **mount-systray** | Python 2 + PyGTK2 + HAL D-Bus (obsoleto) | **Reescritura en Rust (`udisks2` + D-Bus + GTK4)** | `ports/molinux-rust/crates/mount-systray-rs` (`mount-systray`) |
| **EducamosCLM + WebApps** | *Nuevo requisito 2026* | **Lanzador SSB Rust (`gtk4` + `webkit6`) + `.desktop` oficiales JCCM** | `ports/molinux-rust/crates/molinux-webapp-launcher` |
| **Restauración Molinux** | `initramfs.rescate` + `Xdialog` | **Utilidad gráfica segura en Rust (`gtk4`) manteniendo flujo `rescate`** | `ports/molinux-rust/crates/molinux-rescue` |
| **Dr. Geo (`1.1.0`)** | ELF32 C++ GTK2 + Libglade + Guile 1.6 | **Portado nativo C++ 64-bit / GTK3 + Guile 3.0** (conservando `scm/` y ejemplos) | `ports/c-ports/drgeo` |
| **GtkMorph / Xmorph** | ELF32 C + `libmorph` + `libwaili` | **Portado nativo C/C++ 64-bit** (desde upstream/Debian phototools o compatibilidad GTK) | `ports/c-ports/xmorph` |
| **Sunclock (`3.56`) / Cuyo (`2.1`)** | Xlib / SDL 1.2 | **Paquetes nativos Ubuntu 26.04 + config `/etc/Sunclockrc` + `cuyo.desktop`** | Empaquetado meta + config |
| **CrosswordBuilder (`2.16`)** | HTML4 + 14 JS (ISO-8859-1) | **Conversión UTF-8 + servidor/lanzador WebKitGTK + assets con case preservado** | `ports/crosswordbuilder-web` |
| **Sinadura (`2.1.0`)** | JAR envuelto en IzPack (`pack-sinadura`) | **Desempaquetado nativo OpenJDK 21 + ruta `/usr/lib/.../opensc-pkcs11.so` para DNIe** | `ports/java-ports/sinadura` |
| **Java Hot Potatoes (`6.1`)** | `hotpot6.jar` + script `/tmp` + `rm -rf ~/Library` | **Wrapper seguro XDG (`~/.config/javahotpot/`) + OpenJDK 21** | `ports/java-ports/javahotpot` |
| **MolinuxSync (`1.1.2`)** | Python 2 + PyGTK2 + SyncEvolution + EDS | **Portado completo Python 3 + PyGObject GTK3 + SyncEvolution/CardDAV/CalDAV** | `ports/molinuxsync-ng` |
| **Nanny (`2.29.4`)** | Python 2 + `iptables` + `gksudo` | **Portado Python 3 + `nftables` + systemd + Polkit** | `ports/nanny-ng` |
| **Suite TCOS (`0.89 / 0.2.41`)** | Python 2 + PyGTK2 + Medusa FTPS + X11/VNC | **Portado integral Python 3 + PyGObject GTK3 + `initramfs` amd64 + XML-RPC/VNC** | `ports/tcos-ng` |

---

## 2. Especificaciones Detalladas Obtenidas de Binarios Decompilados

### 2.1 `i2e` (`scratch/re_decompiled/i2e.c`, 1,483 líneas)
- **Archivos de datos y configuración:**
  - `/usr/share/i2e/i2e.dict` (`24,218` pares `english : spanish`).
  - `~/.i2e.dict` (aprendizaje del usuario; append protegido por regex de duplicado).
  - `~/.i2erc` (dos enteros guardados al salir: dirección `0=ES->EN | 1=EN->ES`, modo `0=Raw | 1=Exact`).
- **Lógica de búsqueda y UI:**
  - Normalización de tildes españolas (`a->[aá]`, `e->[eé]`, `i->[ií]`, `o->[oó]`, `u->[uúü]`).
  - Sondeo de selección primaria cada `500 ms` (en Wayland/GTK4: portapapeles/selección primaria segura mediante `gdk::Display::primary_clipboard` configurable).
  - Diálogo `Learn` modal con entradas `English` / `Spanish`.
  - Modo consola `i2e-cli` conservado.

### 2.2 `geg` (`scratch/re_decompiled/geg.c`, 5,103 líneas)
- Analizador matemático con prefijos/funciones estándar (`sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `exp`, `log`, `log10`, `sqrt`, `abs`, constantes `pi`, `e`).
- Menús exactos observados en `app()`:
  - **File:** `New All`, `Clear Log`, `Preferences...`, `Quit`
  - **Graph:** `Erase Formulas...`, `Reset Zoom`, `Decimal Spacing`, `Radian Spacing`
  - **Help:** `Help...`, `About...`
- Barra lateral / inferior de entrada de fórmulas múltiples (`formula_add`), lista de fórmulas borrable individualmente, selección de color (`alloc_func_colors`), zoom por caja con ratón, espaciado decimal o de radianes ($\pi$) en los ejes.

### 2.3 `gtkgraph` (`scratch/re_decompiled/gtkgraph.c`, 39,639 líneas)
- Trazado simultáneo de hasta 10 funciones + rango manual/slider de zoom (`callback_zoom_slider`, `callback_zoom_in`, `callback_zoom_out`).
- Ajuste de curvas (*Curve fit*) por mínimos cuadrados polinómico/lineal mostrando *Mean squared error*.
- Ventana auxiliar **Calculadora Aritmética** (`calc_show`/`calc_hide`/`calc_eval` con historial y modo editable).
- Persistencia en `~/.gtkgraphrc` y exportación vectorial/mapa de bits (PS/PDF/SVG/PNG en Cairo moderno).

### 2.4 `kard` (`scratch/re_decompiled/kard.c`, 4,313 líneas)
- **Temas preservados al 100% (`assets/apps/kard/pics/`):**
  - `theme1` ("House", JPG): 12 pares (`ampoule`, `argent`, `bague`, `bol`, `cd`, `livre`, `montre`, `mug`, `poste`, `table`, `telephone`, `tv`).
  - `theme2` ("Colors & Shapes", PNG): 12 pares geométricos (`bluehex`, `cyancircle`, `greenhex`, `greenstar`, `orangecircle`, `oval`, `redsquare`, `rhombus`, `star`, `trapez`, `triangle`, `violetsquare` y sus versiones `*2.png` de distinto color).
- **Modos de juego:** selección de número de cartas (`4`, `8`, `12`, `16`, `20`, `24` cartas), temporizador de volteo (`1` s / `2` s), sonido opcional al acertar o fallar, contador de intentos y reinicio limpio.

### 2.5 `leibnitz` (`scratch/re_decompiled/leibnitz_app.c`, 16,039 líneas + `.rodata`)
- Extraídos de `.rodata` y `0x0806dc70..0x08085700` los cuatro pilares originales de **Leibnitz 1.2.x**:
  1. **Ventana de Expresión (`Leibnitz_Expression`) + Cinta (*Tape*) editable + Keypad:** entrada natural de expresiones, constantes predefinidas (`pi`, `e`, `i`, `j`) y literales hex (`0x...`), aritmética real y compleja (`re`, `im`, `arg`, `conjugate`, `rotate(z, deg)`), combinador paralelo `x|y = x*y/(x+y)`, trigonometría estándar/hiperbólica e inversa (`arctan2(y,x)`), logaritmos (`log(base,x)` / `log10` / `ln` / `log2`), `min`/`max`/`parallel` de aridad variable, historial interactivo de cinta y botones del teclado numérico clásico (`THXKeyPad`).
  2. **Ventana de Gráficas (`Leibnitz_Plot`):** múltiple superposición de curvas $f(x)$, leyendas interactivas, zoom por selección rectangular, escala lineal/logarítmica, cursores duales con lectura $\Delta x, \Delta y$, tabla de marcas y exportación PDF/EPS/SVG/PNG.
  3. **Ventana de Constantes Nombradas (`Leibnitz_Constants`):** tabla editable de variables/constantes evaluadas simbólicamente con detección de dependencias y subíndices visuales.
  4. **Conversor de Bases (`Leibnitz_Base_Conversion`):** sincronización instantánea Base 2 (padding en bloques de 8 bits), Base 8, Base 10 y Base 16 (padding en múltiplos de 2 dígitos).

### 2.6 `gonvert` (`assets/apps/gonvert/gonvert_units.json`)
- Extraídas las **51 categorías** y **981 unidades** exactas del script `gonvert 0.2.25` junto con sus 9 modelos matemáticos: `m` (multiplicador lineal), `inv` (inverso, ej. L/100km ↔ mpg), `gof` / `ofg` (ganancia/offset, temperaturas C/F/K/R), `slo` / `dso` (interpolación lineal por tramos, calibres de cable AWG), `b` (bases numéricas), `r` (números romanos) y `f` (funciones compuestas).

### 2.7 `uda-welcome` (`uda-welcome.py` + `configuration.xml`)
- Lee `/usr/share/uda-welcome/data/configuration.xml` (`10` páginas activas + multimedia `370x280` imagen/vídeo con GStreamer + texto `355x280`), checkbox `"Volver a mostrar este mensaje"` que controla `~/.config/autostart/uda-welcome.desktop`, ampliable en 2026 con diapositivas de bienvenida a **EducamosCLM** y novedades de arquitectura moderna.
