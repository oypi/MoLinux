#!/usr/bin/env python3
"""Generate modern Molinux 7.0 «Cervantes» artwork for uda-welcome slides and Calamares welcome banner.
Zero Molinux 6.2 watermarks, zero statutory government seals."""

import math
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont


def load_font(size: int, bold: bool = False):
    candidates = [
        "/usr/share/fonts/truetype/ubuntu/Ubuntu-B.ttf"
        if bold
        else "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
        if bold
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for c in candidates:
        if Path(c).is_file():
            return ImageFont.truetype(c, size)
    return ImageFont.load_default()


def draw_mini_windmill(im: Image.Image, cx: int, cy: int, scale: float, door_rgb=(124, 16, 34, 255)):
    d = ImageDraw.Draw(im)
    tw_top = int(12 * scale)
    tw_bot = int(20 * scale)
    th = int(46 * scale)
    cap_h = int(14 * scale)
    d.polygon([(cx - tw_top, cy), (cx + tw_top, cy), (cx + tw_bot, cy + th), (cx - tw_bot, cy + th)], fill=(255, 255, 255, 248))
    d.polygon([(cx - tw_top - 2, cy), (cx + tw_top + 2, cy), (cx, cy - cap_h)], fill=(255, 226, 226, 250))
    d.rounded_rectangle([cx - int(4 * scale), cy + th - int(14 * scale), cx + int(4 * scale), cy + th], radius=max(2, int(4 * scale)), fill=door_rgb)
    hub_x, hub_y = cx, cy - int(2 * scale)
    arm_len = int(40 * scale)
    sail_w = max(2, int(6 * scale))
    for deg in (45, 135, 225, 315):
        rad = math.radians(deg)
        px, py = -math.sin(rad), math.cos(rad)
        ex, ey = hub_x + int(math.cos(rad) * arm_len), hub_y + int(math.sin(rad) * arm_len)
        d.line([(hub_x, hub_y), (ex, ey)], fill=(255, 255, 255, 250), width=max(2, int(3 * scale)))
        sx0, sy0 = hub_x + int(math.cos(rad) * (10 * scale)), hub_y + int(math.sin(rad) * (10 * scale))
        d.polygon([(sx0, sy0), (ex, ey), (ex + int(px * sail_w), ey + int(py * sail_w)), (sx0 + int(px * sail_w), sy0 + int(py * sail_w))],
                  outline=(255, 255, 255, 235), fill=(255, 240, 240, 150))
    d.ellipse([hub_x - int(4 * scale), hub_y - int(4 * scale), hub_x + int(4 * scale), hub_y + int(4 * scale)], fill=(255, 255, 255, 255))


def fit_cover(im: Image.Image, tw: int, th: int) -> Image.Image:
    im = im.convert("RGB")
    sw, sh = im.size
    scale = max(tw / sw, th / sh)
    nw, nh = int(sw * scale), int(sh * scale)
    im = im.resize((nw, nh), Image.Resampling.LANCZOS)
    x0, y0 = (nw - tw) // 2, (nh - th) // 2
    return im.crop((x0, y0, x0 + tw, y0 + th))


def add_photo_card(bg_path: Path, title: str, subtitle: str, badge_label: str, chips: list[str], out_path: Path, tint=(54, 8, 18), blend=0.58):
    w, h = 740, 560
    bg = fit_cover(Image.open(bg_path), w, h)
    canvas = Image.blend(bg, Image.new("RGB", (w, h), tint), blend).convert("RGBA")
    d = ImageDraw.Draw(canvas)

    # Top crimson header strip
    d.rounded_rectangle([28, 28, w - 28, 118], radius=18, fill=(108, 14, 30, 224), outline=(244, 194, 200, 180), width=2)
    draw_mini_windmill(canvas, 76, 63, 0.56, door_rgb=(96, 12, 26, 255))
    d.text((120, 44), "molinuX 7.0 «Cervantes»", font=load_font(26, bold=True), fill=(255, 255, 255, 252))
    d.text((120, 78), badge_label, font=load_font(15, bold=False), fill=(252, 214, 200, 240))

    # Bottom frosted glass feature card
    d.rounded_rectangle([28, 304, w - 28, h - 28], radius=20, fill=(24, 10, 16, 218), outline=(240, 165, 130, 170), width=2)
    d.text((52, 326), title, font=load_font(28, bold=True), fill=(255, 240, 232, 255))
    d.text((52, 368), subtitle, font=load_font(17, bold=False), fill=(232, 220, 218, 245))

    # Chips row
    cx, cy = 52, 434
    chip_font = load_font(16, bold=True)
    for chip in chips:
        tb = d.textbbox((0, 0), chip, font=chip_font)
        cw = (tb[2] - tb[0]) + 28
        if cx + cw > w - 52:
            cx = 52
            cy += 44
        d.rounded_rectangle([cx, cy, cx + cw, cy + 34], radius=10, fill=(143, 26, 51, 235), outline=(244, 194, 200, 180), width=1)
        d.text((cx + 14, cy + 7), chip, font=chip_font, fill=(255, 255, 255, 252))
        cx += cw + 12

    out_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.convert("RGB").save(out_path, quality=92)


def add_matrix_card(title: str, subtitle: str, cards: list[tuple[str, str, tuple[int, int, int]]], out_path: Path):
    w, h = 740, 560
    im = Image.new("RGBA", (w, h), (26, 12, 18, 255))
    d = ImageDraw.Draw(im)
    for y in range(h):
        t = y / (h - 1)
        r = int(42 * (1 - t) + 18 * t)
        g = int(10 * (1 - t) + 14 * t)
        b = int(18 * (1 - t) + 28 * t)
        d.line([(0, y), (w, y)], fill=(r, g, b, 255))

    d.rounded_rectangle([24, 24, w - 24, 108], radius=16, fill=(116, 16, 34, 240), outline=(244, 194, 200, 180), width=2)
    draw_mini_windmill(im, 68, 56, 0.50, door_rgb=(96, 12, 26, 255))
    d.text((108, 36), title, font=load_font(25, bold=True), fill=(255, 255, 255, 255))
    d.text((108, 70), subtitle, font=load_font(15, bold=False), fill=(250, 210, 192, 240))

    cols = 2
    cw, ch = 334, 190
    for idx, (ctitle, cdesc, accent) in enumerate(cards[:4]):
        row, col = divmod(idx, cols)
        x0 = 28 + col * (cw + 16)
        y0 = 128 + row * (ch + 16)
        d.rounded_rectangle([x0, y0, x0 + cw, y0 + ch], radius=16, fill=(38, 24, 32, 245), outline=accent + (210,), width=2)
        d.rounded_rectangle([x0 + 16, y0 + 16, x0 + 64, y0 + 24], radius=4, fill=accent + (255,))
        d.text((x0 + 16, y0 + 38), ctitle, font=load_font(21, bold=True), fill=(255, 246, 240, 255))
        # Wrap short lines cleanly
        words = cdesc.split()
        lines, cur = [], ""
        f = load_font(15, bold=False)
        for word in words:
            cand = (cur + " " + word).strip()
            if d.textbbox((0, 0), cand, font=f)[2] <= cw - 32:
                cur = cand
            else:
                lines.append(cur)
                cur = word
        if cur:
            lines.append(cur)
        for li, ln in enumerate(lines[:4]):
            d.text((x0 + 16, y0 + 76 + li * 23), ln, font=f, fill=(224, 214, 214, 240))

    out_path.parent.mkdir(parents=True, exist_ok=True)
    im.convert("RGB").save(out_path, quality=92)


def add_wallpapers_collage(wp_dir: Path, out_path: Path):
    w, h = 740, 560
    im = Image.new("RGBA", (w, h), (30, 10, 16, 255))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([24, 22, w - 24, 96], radius=16, fill=(116, 16, 34, 240), outline=(244, 194, 200, 180), width=2)
    d.text((44, 34), "Fondos Cervantes · Castilla-La Mancha", font=load_font(24, bold=True), fill=(255, 255, 255, 255))
    d.text((44, 65), "5 fotografías libres (Consuegra, Criptana, Toledo, Cuenca, Ruidera) + clásicos", font=load_font(14, bold=False), fill=(248, 210, 192, 240))

    tiles = [
        ("cervantes-01-consuegra.jpg", "Consuegra"),
        ("cervantes-02-criptana.jpg", "Criptana"),
        ("cervantes-03-toledo.jpg", "Toledo"),
        ("cervantes-04-cuenca.jpg", "Cuenca"),
        ("cervantes-05-ruidera.jpg", "Ruidera"),
    ]
    rects = [
        (24, 114, 356, 322),
        (374, 114, 716, 322),
        (24, 340, 242, 536),
        (260, 340, 478, 536),
        (496, 340, 716, 536),
    ]
    lbl_font = load_font(15, bold=True)
    for (fname, label), (x0, y0, x1, y1) in zip(tiles, rects):
        tile = fit_cover(Image.open(wp_dir / fname), x1 - x0, y1 - y0).convert("RGBA")
        im.paste(tile, (x0, y0))
        d.rounded_rectangle([x0 + 8, y1 - 36, x0 + 124, y1 - 8], radius=8, fill=(24, 8, 14, 210))
        d.text((x0 + 16, y1 - 31), label, font=lbl_font, fill=(255, 240, 232, 255))
        d.rectangle([x0, y0, x1, y1], outline=(244, 194, 200, 180), width=2)

    out_path.parent.mkdir(parents=True, exist_ok=True)
    im.convert("RGB").save(out_path, quality=92)


def generate_calamares_welcome(wp_dir: Path, out_path: Path):
    w, h = 760, 160
    bg = fit_cover(Image.open(wp_dir / "cervantes-01-consuegra.jpg"), w, h)
    im = Image.blend(bg, Image.new("RGB", (w, h), (78, 12, 26)), 0.72).convert("RGBA")
    d = ImageDraw.Draw(im)
    draw_mini_windmill(im, 82, 62, 0.85, door_rgb=(96, 12, 26, 255))
    d.text((146, 34), "molinuX 7.0 «Cervantes»", font=load_font(38, bold=True), fill=(255, 255, 255, 255))
    d.text((148, 88), "Instalador del sistema educativo comunitario · Ubuntu 26.04 LTS · GNOME 50", font=load_font(17, bold=False), fill=(252, 218, 204, 245))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    im.convert("RGB").save(out_path, quality=92)


def main():
    if len(sys.argv) != 4:
        print("Usage: gen_welcome_artwork.py <repo_root> <slides_out_dir> <calamares_welcome_out_or_->", file=sys.stderr)
        sys.exit(2)

    repo = Path(sys.argv[1])
    wp_dir = repo / "assets" / "wallpapers"
    slides_dir = Path(sys.argv[2])
    cal_out = sys.argv[3]

    add_photo_card(
        wp_dir / "cervantes-01-consuegra.jpg",
        "Escritorio Libre para Centros",
        "Ubuntu 26.04 LTS (64 bits) · GNOME 50 · GTK 4 & Rust",
        "Edición Comunitaria Educativa (GPL-3.0, sin afiliación JCCM)",
        ["Ubuntu 26.04 LTS", "GNOME 50", "GPL-3.0"],
        slides_dir / "slide_01_intro.png",
    )
    add_matrix_card(
        "Escritorio Moderno y Categorizado",
        "Accede al dock inferior o pulsa Super para abrir la vista de actividades",
        [
            ("Educación y STEM", "GeoGebra, Kalzium, Stellarium, Step, wxMaxima, Octave y GCompris.", (224, 92, 112)),
            ("Robótica y Código", "Thonny Python, Geany, Arduino IDE, KiCad, Fritzing y SimulIDE.", (120, 178, 232)),
            ("Oficina y PDF", "LibreOffice completo en español, Sinadura firma digital y PDF Arranger.", (112, 204, 152)),
            ("Arte y Multimedia", "OpenBoard PDI, GIMP, Krita, Inkscape, Blender, Kdenlive y MuseScore.", (238, 176, 98)),
        ],
        slides_dir / "slide_02_apps.png",
    )
    add_photo_card(
        wp_dir / "cervantes-02-criptana.jpg",
        "Firefox Nativo y EducamosCLM",
        "Repositorio oficial APT de Mozilla + accesos directos para alumnado y docentes",
        "Navegación segura sin paquetes Snap forzados",
        ["Firefox APT", "EducamosCLM", "Filtro Escolar", "DNIe PKCS#11"],
        slides_dir / "slide_03_firefox.png",
        tint=(24, 34, 62),
        blend=0.56,
    )
    add_matrix_card(
        "Perfiles Escolares y Control de Aula",
        "Herramientas integradas para TIC, profesorado y alumnado protegido",
        [
            ("Flotas y Perfiles", "molinux-fleet aplica roles Alumno, Profesorado o Dirección/TIC con SSH y Ansible.", (224, 92, 112)),
            ("Modo Congelado", "molinux-freeze protege el arranque en modo efímero overlayroot o persistente.", (112, 204, 152)),
            ("Monitor de Aula", "TCOS-NG con cifrado HMAC-SHA256, allowlist docente y elevación polkit.", (120, 178, 232)),
            ("Cortafuegos y Filtro", "UFW activo, AppArmor, ClamAV y control parental nanny-ng por categorías.", (238, 176, 98)),
        ],
        slides_dir / "slide_04_control.png",
    )
    add_photo_card(
        wp_dir / "cervantes-03-toledo.jpg",
        "Manuales Locales sin Conexión",
        "Guía del Estudiante, Manual de Profesorado y Manual Técnico de Dirección",
        "Pulsa «Manuales» aquí abajo o el icono salvavidas en el escritorio",
        ["Sin Internet", "3 Manuales", "Atajos rápidos"],
        slides_dir / "slide_05_manuales.png",
        tint=(48, 24, 18),
        blend=0.54,
    )
    add_wallpapers_collage(wp_dir, slides_dir / "slide_06_fondos.png")
    add_matrix_card(
        "Software con Flathub y Repositorios",
        "Instala aplicaciones educativas adicionales desde GNOME Software o APT",
        [
            ("Flathub Listo", "Integrado directamente en Tienda de Software para instalar apps verificadas.", (120, 178, 232)),
            ("Repositorios Ubuntu", "Ramas main, restricted, universe y multiverse habilitadas de fábrica.", (224, 92, 112)),
            ("Mozilla APT Oficial", "Firefox nativo .deb con actualizaciones de seguridad directas.", (238, 176, 98)),
            ("Actualizaciones", "Actualizaciones desatendidas de seguridad listas tras la instalación.", (112, 204, 152)),
        ],
        slides_dir / "slide_07_software.png",
    )
    add_matrix_card(
        "Ofimática Libre, PDI y Firma Digital",
        "Todo preparado para preparar clases, proyectar y firmar documentos oficiales",
        [
            ("LibreOffice ES", "Writer, Calc, Impress, Math y Draw completos con diccionarios en español.", (120, 178, 232)),
            ("OpenBoard PDI", "Pizarra digital interactiva lista para pantallas táctiles y proyectores.", (224, 92, 112)),
            ("Sinadura + DNIe", "Firma electrónica PDF compatible con OpenSC PKCS#11 y lector de tarjetas.", (112, 204, 152)),
            ("Edición PDF", "Organiza, fusiona y recorta cuadernillos con PDF Arranger y Papers.", (238, 176, 98)),
        ],
        slides_dir / "slide_08_ofimatica.png",
    )
    add_photo_card(
        wp_dir / "cervantes-04-cuenca.jpg",
        "Robótica, Electrónica y Geometría",
        "Laboratorio STEM completo: Thonny, Arduino IDE, KiCad, Fritzing, SimulIDE y Dr. Geo",
        "Ideal para aulas de Tecnología, Digitalización y FP",
        ["Arduino", "KiCad", "Fritzing", "Thonny", "GeoGebra"],
        slides_dir / "slide_09_stem.png",
        tint=(24, 40, 34),
        blend=0.56,
    )
    add_photo_card(
        wp_dir / "cervantes-05-ruidera.jpg",
        "Homenaje Comunitario GPL-3.0",
        "Preserva el espíritu y herramientas clásicas de Molinux (i2e, geg, kard, leibnitz, drgeo)",
        "Proyecto independiente mantenido por oneypi (oypi) · Ubuntu 26.04 LTS",
        ["Código Abierto", "Ports Rust/GTK4", "Molinux 1.0–7.0"],
        slides_dir / "slide_10_comunidad.png",
        tint=(22, 42, 46),
        blend=0.55,
    )

    if cal_out != "-":
        generate_calamares_welcome(wp_dir, Path(cal_out))


if __name__ == "__main__":
    main()
