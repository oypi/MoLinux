#!/usr/bin/env python3
"""Generate high-contrast community Molinux 7.0 «Cervantes» badges & derived wallpaper
using an independent windmill emblem of La Mancha (without statutory government seals)."""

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


def extract_white_crop(src_img: Image.Image, box):
    crop = src_img.crop(box).convert("RGBA")
    px = crop.load()
    w, h = crop.size
    for y in range(h):
        for x in range(w):
            r, g, b, _ = px[x, y]
            lum = (r + g + b) / 3.0
            blueness = b - r
            if r > 185 and g > 185 and b > 185 and blueness < 45:
                alpha = min(255, int((lum - 170) * 3.0))
                px[x, y] = (255, 255, 255, max(0, alpha))
            else:
                px[x, y] = (255, 255, 255, 0)
    bbox = crop.getbbox()
    return crop.crop(bbox) if bbox else crop


def make_squircle_badge(size: int, top_rgb, bot_rgb, border_rgb):
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    grad = Image.new("RGBA", (size, size))
    draw_g = ImageDraw.Draw(grad)
    for y in range(size):
        t = y / max(1, size - 1)
        r = int(top_rgb[0] * (1 - t) + bot_rgb[0] * t)
        g = int(top_rgb[1] * (1 - t) + bot_rgb[1] * t)
        b = int(top_rgb[2] * (1 - t) + bot_rgb[2] * t)
        draw_g.line([(0, y), (size, y)], fill=(r, g, b, 255))
    mask = Image.new("L", (size, size), 0)
    pad = max(4, size // 24)
    rad = size // 5
    ImageDraw.Draw(mask).rounded_rectangle(
        [pad, pad, size - pad, size - pad], radius=rad, fill=255
    )
    im.paste(grad, (0, 0), mask)
    ImageDraw.Draw(im).rounded_rectangle(
        [pad, pad, size - pad, size - pad],
        radius=rad,
        outline=border_rgb + (230,),
        width=max(2, size // 64),
    )
    return im


def draw_windmill(im: Image.Image, cx: int, cy: int, scale: float, door_rgb=(115, 18, 34, 255)):
    """Draw a clean minimalist white La Mancha windmill emblem."""
    d = ImageDraw.Draw(im)
    # Tapered conical tower + pointed cap
    tw_top = int(12 * scale)
    tw_bot = int(20 * scale)
    th = int(46 * scale)
    cap_h = int(14 * scale)
    d.polygon(
        [
            (cx - tw_top, cy),
            (cx + tw_top, cy),
            (cx + tw_bot, cy + th),
            (cx - tw_bot, cy + th),
        ],
        fill=(255, 255, 255, 245),
    )
    d.polygon(
        [(cx - tw_top - 2, cy), (cx + tw_top + 2, cy), (cx, cy - cap_h)],
        fill=(255, 226, 226, 250),
    )
    # Arched doorway cutout hint
    d.rounded_rectangle(
        [cx - int(4 * scale), cy + th - int(14 * scale), cx + int(4 * scale), cy + th],
        radius=max(2, int(4 * scale)),
        fill=door_rgb,
    )
    # 4 rotated windmill sails
    hub_x, hub_y = cx, cy - int(2 * scale)
    arm_len = int(40 * scale)
    sail_w = max(2, int(6 * scale))
    for deg in (45, 135, 225, 315):
        rad = math.radians(deg)
        px = -math.sin(rad)
        py = math.cos(rad)
        ex = hub_x + int(math.cos(rad) * arm_len)
        ey = hub_y + int(math.sin(rad) * arm_len)
        d.line([(hub_x, hub_y), (ex, ey)], fill=(255, 255, 255, 250), width=max(2, int(3 * scale)))
        # Lattice sail strip
        sx0 = hub_x + int(math.cos(rad) * (10 * scale))
        sy0 = hub_y + int(math.sin(rad) * (10 * scale))
        poly = [
            (sx0, sy0),
            (ex, ey),
            (ex + int(px * sail_w), ey + int(py * sail_w)),
            (sx0 + int(px * sail_w), sy0 + int(py * sail_w)),
        ]
        d.polygon(poly, outline=(255, 255, 255, 235), fill=(255, 240, 240, 145))
    d.ellipse(
        [hub_x - int(4 * scale), hub_y - int(4 * scale), hub_x + int(4 * scale), hub_y + int(4 * scale)],
        fill=(255, 255, 255, 255),
    )


def main():
    if len(sys.argv) != 5:
        print(
            "Usage: gen_icons_and_art.py <repo_root> <dist_logo_out> <installer_icon_out> <wallpaper_out_or_->",
            file=sys.stderr,
        )
        sys.exit(2)

    repo = Path(sys.argv[1])
    dist_out = Path(sys.argv[2])
    inst_out = Path(sys.argv[3])
    wp_out = Path(sys.argv[4])

    uda_logo = Image.open(repo / "assets" / "uda-welcome" / "images" / "logo.png")
    molinux_word = extract_white_crop(uda_logo, (10, 8, 225, 62))

    # 1. Crisp 256x256 crimson institutional squircle with La Mancha Windmill + white molinuX
    badge = make_squircle_badge(256, (168, 28, 50), (105, 14, 28), (244, 194, 200))
    draw_windmill(badge, 128, 86, 1.05)

    mw = 188
    mh = max(1, int(molinux_word.height * (mw / max(1, molinux_word.width))))
    word_rs = molinux_word.resize((mw, mh), Image.Resampling.LANCZOS)
    badge.alpha_composite(word_rs, ((256 - mw) // 2, 160))
    dist_out.parent.mkdir(parents=True, exist_ok=True)
    badge.save(dist_out)

    # 2. Distinct emerald/teal 128x128 installer badge (windmill + install arrow)
    inst = make_squircle_badge(128, (15, 118, 110), (13, 74, 70), (167, 243, 208))
    draw_windmill(inst, 64, 38, 0.48, door_rgb=(14, 96, 90, 255))
    d_inst = ImageDraw.Draw(inst)
    d_inst.rounded_rectangle([38, 96, 90, 106], radius=4, fill=(255, 255, 255, 245))
    d_inst.polygon(
        [(64, 92), (46, 76), (57, 76), (57, 66), (71, 66), (71, 76), (82, 76)],
        fill=(255, 255, 255, 245),
    )
    inst_out.parent.mkdir(parents=True, exist_ok=True)
    inst.save(inst_out)

    # 3. Horizontal lockup (windmill + Molinux 7.0 «Cervantes») for Plymouth & Browser Home Banner
    horiz = make_squircle_badge(124, (148, 22, 42), (82, 10, 22), (244, 194, 200))
    # Resize pill canvas to crisp 560x124 rounded banner
    horiz = Image.new("RGBA", (560, 124), (0, 0, 0, 0))
    d_h = ImageDraw.Draw(horiz)
    d_h.rounded_rectangle(
        [4, 4, 556, 120],
        radius=26,
        fill=(124, 16, 34, 232),
        outline=(244, 194, 200, 210),
        width=2,
    )
    draw_windmill(horiz, 68, 48, 0.88, door_rgb=(105, 14, 28, 255))
    f_title = load_font(42, bold=True)
    f_ver = load_font(38, bold=True)
    f_sub = load_font(18, bold=False)
    d_h.text((132, 18), "molinuX", font=f_title, fill=(255, 255, 255, 252))
    tb = d_h.textbbox((132, 18), "molinuX", font=f_title)
    d_h.text((tb[2] + 14, 21), "7.0", font=f_ver, fill=(255, 208, 186, 255))
    d_h.text(
        (134, 76),
        "«Cervantes» · Educación CLM (Comunitario)",
        font=f_sub,
        fill=(252, 232, 224, 240),
    )
    horiz_dist = dist_out.with_name("molinux_logo_horizontal.png")
    horiz_dist.parent.mkdir(parents=True, exist_ok=True)
    horiz.save(horiz_dist)

    # 4. Derived Molinux 7.0 «Cervantes» dark-crimson Consuegra splash + wallpaper & Slide 1 intro
    if str(wp_out) != "-":
        src_c = Image.open(repo / "assets" / "wallpapers" / "cervantes-01-consuegra.jpg").convert("RGB")
        # 1920x1080 dark crimson duotone vignette (zero 6.2 watermark, zero government crest)
        splash = src_c.resize((1920, 1080), Image.Resampling.LANCZOS)
        tint = Image.new("RGB", (1920, 1080), (54, 8, 18))
        splash = Image.blend(splash, tint, 0.74)
        splash.save(wp_out.with_name("cervantes-splash-bg.jpg"), quality=92)

        wp = Image.open(repo / "assets" / "wallpapers" / "molinux-wallpaper.jpg").convert("RGB")
        w, h = wp.size
        patch = wp.crop((235, h - 220, 415, h)).resize((235, 220), Image.Resampling.BICUBIC)
        wp.paste(patch, (0, h - 220))
        draw_wp = ImageDraw.Draw(wp)
        draw_wp.text(
            (38, h - 86),
            "Molinux 7.0 «Cervantes»",
            font=load_font(30, bold=True),
            fill=(245, 232, 210),
        )
        draw_wp.text(
            (38, h - 48),
            "Edición Comunitaria Educativa · Castilla-La Mancha · Ubuntu 26.04 LTS",
            font=load_font(16, bold=False),
            fill=(220, 198, 175),
        )
        wp_out.parent.mkdir(parents=True, exist_ok=True)
        wp.save(wp_out, quality=92)


if __name__ == "__main__":
    main()
