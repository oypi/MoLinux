#!/usr/bin/env bash
# Reproducible 64-bit native build of Dr. Geo 1.1.0 (Guile 3.0 + static libglade-2.6.4 + GTK 2.24)
# for Molinux Revival 2026 (Ubuntu 26.04 amd64).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
VENDOR_DIR="$(cd "$SCRIPT_DIR/../vendor" && pwd)"
DRGEO_SRC="${1:-${HOME}/src_ports/drgeo-1.1.0}"
LIBGLADE_SRC="${2:-${HOME}/src_ports/libglade-2.6.4}"
STAGE_DIR="${3:-/tmp/drgeo_stage}"

if [ ! -d "$DRGEO_SRC" ] && [ -f "$VENDOR_DIR/drgeo_1.1.0.orig.tar.gz" ]; then
    rm -rf /tmp/vendor_drgeo_src && mkdir -p /tmp/vendor_drgeo_src
    tar -xf "$VENDOR_DIR/drgeo_1.1.0.orig.tar.gz" -C /tmp/vendor_drgeo_src --strip-components=1
    DRGEO_SRC="/tmp/vendor_drgeo_src"
fi
if [ ! -d "$LIBGLADE_SRC" ] && [ -f "$VENDOR_DIR/libglade-2.6.4.tar.bz2" ]; then
    rm -rf /tmp/vendor_libglade_src && mkdir -p /tmp/vendor_libglade_src
    tar -xf "$VENDOR_DIR/libglade-2.6.4.tar.bz2" -C /tmp/vendor_libglade_src --strip-components=1
    LIBGLADE_SRC="/tmp/vendor_libglade_src"
fi

GLADE_STAGE="/tmp/libglade2_stage/opt/libglade2"
BUILD_DRGEO="/tmp/build_drgeo_clean"
SHIM_INC="$SCRIPT_DIR/include"

if [ ! -f "$GLADE_STAGE/lib/libglade-2.0.a" ]; then
    rm -rf /tmp/build_libglade2
    cp -a "$LIBGLADE_SRC" /tmp/build_libglade2
    cd /tmp/build_libglade2
    CFLAGS="-O2 -Wno-deprecated-declarations -Wno-implicit-function-declaration" \
      ./configure --prefix=/opt/libglade2 --enable-static --disable-shared --disable-gtk-doc
    make -j"$(nproc)" -C glade || make -j"$(nproc)" || true
    make DESTDIR=/tmp/libglade2_stage install-exec || make -C glade DESTDIR=/tmp/libglade2_stage install || true
    make DESTDIR=/tmp/libglade2_stage install-gladeincludeHEADERS 2>/dev/null || make -C glade DESTDIR=/tmp/libglade2_stage install
fi

mkdir -p "$GLADE_STAGE/lib/pkgconfig"
cat > "$GLADE_STAGE/lib/pkgconfig/libglade-2.0.pc" <<EOF
prefix=$GLADE_STAGE
exec_prefix=\${prefix}
libdir=\${exec_prefix}/lib
includedir=\${prefix}/include

Name: Libglade
Description: a library for dynamically loading GLADE interface files
Version: 2.6.4
Requires: gtk+-2.0 libxml-2.0
Libs: -L\${libdir} -lglade-2.0 -lgmodule-2.0
Cflags: -I\${includedir}/libglade-2.0
EOF

rm -rf "$BUILD_DRGEO" "$STAGE_DIR"
cp -a "$DRGEO_SRC" "$BUILD_DRGEO"
cd "$BUILD_DRGEO"

# Molinux 6.2 Edu customization: default browser x-www-browser + 64-bit & Guile 3.0 Scheme fixes
sed -i 's/"mozilla"/"x-www-browser"/g; s/"galeon"/"x-www-browser"/g' drgenius_config.cc

python3 - <<'PY'
from pathlib import Path

for scm in Path(".").rglob("*.scm"):
    if scm.name == "drgeo_scm_interface.scm":
        s = scm.read_text(encoding="utf-8", errors="replace")
        scm.write_text(s.replace("((coordinate) ())", "((coordinate) '())"), encoding="utf-8")
    elif scm.name in {
        "drgeo_scm_interface_constant_es.scm",
        "drgeo_scm_interface_constant_fr.scm",
        "drgeo_scm_interface_constant_nl.scm",
    }:
        raw = scm.read_bytes()
        try:
            raw.decode("utf-8")
        except UnicodeDecodeError:
            scm.write_text(raw.decode("iso-8859-1"), encoding="utf-8")
    elif scm.name == "drgeo_scm_interface_constant_sr.scm":
        out = []
        for line in scm.read_text(encoding="utf-8", errors="replace").splitlines():
            replaced = False
            for src_kw, target_kw in [("define", "define"), ("lets", "let*"), ("let", "let"), ("set!", "set!"), ("if", "if"), ("begin", "begin")]:
                suffix = f" {src_kw})"
                if line.strip().startswith("(define ") and line.strip().endswith(suffix):
                    alias = line.strip()[len("(define "):-len(suffix)].strip()
                    out.append(f"(define-syntax {alias} (identifier-syntax {target_kw}))")
                    replaced = True
                    break
            if not replaced:
                out.append(line)
        scm.write_text("\n".join(out) + "\n", encoding="utf-8")

for path, is_extern in [("geo/drgeo_dialog.cc", False), ("geo/drgeo_figure.cc", True)]:
    with open(path, "r", encoding="utf-8", errors="replace") as f:
        s = f.read()
    old = ("extern " if is_extern else "") + "struct\n{\n  drgeoPoint mouse;\n  drgeoFigure *figure;\n}\ndrgeoDialogData;"
    new = "struct DrgeoDialogData {\n  drgeoPoint mouse;\n  drgeoFigure *figure;\n};\n" + (
        "extern struct DrgeoDialogData drgeoDialogData;" if is_extern else "struct DrgeoDialogData drgeoDialogData;"
    )
    s = s.replace(old, new, 1)
    if path == "geo/drgeo_figure.cc":
        s = s.replace('  atoi (drgeoConfigGet (":undoLevel"));', '  return atoi (drgeoConfigGet (":undoLevel"));')
    with open(path, "w", encoding="utf-8") as f:
        f.write(s)

with open("geo/drgeo_script.cc", "r", encoding="utf-8", errors="replace") as f:
    s = f.read()
s = s.replace('"(undefine script%d)", this', '"(undefine script%lu)", (unsigned long)this')
s = s.replace('"(script%d", this', '"(script%lu", (unsigned long)this')
s = s.replace('" %d", g_list_nth_data (parentList, nb)', '" %lu", (unsigned long)g_list_nth_data (parentList, nb)')
s = s.replace('"(define (script%d", this', '"(define (script%lu", (unsigned long)this')
with open("geo/drgeo_script.cc", "w", encoding="utf-8") as f:
    f.write(s)

with open("drgenius_mdi.cc", "r", encoding="utf-8", errors="replace") as f:
    s = f.read()
s = s.replace(
    'on_drgeoMain_delete_event (GtkWidget * widget, GdkEvent * event, gpointer data)\n{\n  quit_cb (widget, data);\n}',
    'on_drgeoMain_delete_event (GtkWidget * widget, GdkEvent * event, gpointer data)\n{\n  quit_cb (widget, data);\n  return TRUE;\n}'
)
with open("drgenius_mdi.cc", "w", encoding="utf-8") as f:
    f.write(s)
PY

export PKG_CONFIG_PATH="$GLADE_STAGE/lib/pkgconfig"
export GUILE="guile-3.0"
export GUILE_CONFIG="pkg-config guile-3.0"
export GUILE_CFLAGS="-I$SHIM_INC $(pkg-config --cflags guile-3.0)"
export GUILE_LDFLAGS="$(pkg-config --libs guile-3.0) -lgmodule-2.0"

ac_cv_path_GUILE=$(command -v guile-3.0 || command -v guile) \
CPPFLAGS="-I$SHIM_INC -I$GLADE_STAGE/include/libglade-2.0 $(pkg-config --cflags guile-3.0)" \
CXXFLAGS="-O2 -std=gnu++98 -fpermissive -Wno-write-strings -Wno-narrowing -Wno-deprecated-declarations" \
CFLAGS="-O2 -std=gnu11 -Wno-implicit-function-declaration -Wno-deprecated-declarations" \
LDFLAGS="-Wl,--export-dynamic" \
  ./configure --prefix=/usr --enable-shared=no

make -j"$(nproc)"
make DESTDIR="$STAGE_DIR" install

echo "Staged Dr. Geo 1.1.0 (amd64) into $STAGE_DIR"
