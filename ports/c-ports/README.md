# C / C++ Native amd64 Ports (Molinux 2026)

- **`drgeo/` (`Dr. Geo 1.1.0`, GPL, Hilaire Fernandes):**
  - Recompiled natively for Ubuntu 26.04 `amd64` against **Guile 3.0** via a clean C compatibility shim ([gh.h](include/guile/gh.h)) and a static build of GNOME `libglade 2.6.4` (`libglade-2.0.a`).
  - Fixes 64-bit pointer formatting (`%lu`), `DrgeoDialogData` external linkage, non-void return values, and restores the Molinux 6.2 `x-www-browser` help integration.
  - Reproducible build: `bash ports/c-ports/drgeo/build_drgeo.sh`.

- **`xmorph/` (`xmorph` / `gtkmorph`, GPL):**
  - Compiled natively for `amd64` from Debian phototools sources with `-std=gnu11 -fgnu89-inline` compatibility flags producing `gtkmorph`, `morph`, and `libmorph.so.1.0.0`.
  - Reproducible build: `bash ports/c-ports/xmorph/build_xmorph.sh`.
