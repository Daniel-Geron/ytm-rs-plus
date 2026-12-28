"""ytm-rs-plus's app icon: a singing screen (closed happy eyes, an open "o" mouth), coral at
the top shading into red, in the style of the user's other native apps.

Drawn from shapes at 8x and averaged down at every size, so even 16 px stays crisp; at 48 px
and below the screen's edges sit on whole pixels. The gradient is mixed in OKLab.
Writes assets/icon/icon.ico, icon.png, icon-macos-16.png and site/badge/classic.png.
Then run `cargo test --locked -- --ignored regenerate_the_bundle_icon` for icon-macos.png.

    python assets/icon/make_icon.py
"""

import io
import math
import os
import struct

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CORAL = (0xFF, 0x6A, 0x4D)
RED = (0xE8, 0x17, 0x3A)
WHITE = np.array((255.0, 255.0, 255.0))
# The red icons keep green and blue above 0 (appicon.rs, the_red_icons_have_no_zero_green_or_blue).
FLOOR = 1
# The screen in 64-unit design coordinates, centered. As wide as this so that, shrunk for the
# macOS Dock, it's about as wide as the other icons (classic_and_the_others_are_about_as_wide_in_the_dock).
SCREEN_X0, SCREEN_Y0, RADIUS = 2.0, 6.5, 15.0


def oklab(rgb):
    c = np.asarray(rgb, float) / 255.0
    r, g, b = np.moveaxis(np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4), -1, 0)
    l = np.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
    m = np.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
    s = np.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
    return np.stack([0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
                     1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
                     0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s], -1)


def srgb(lab):
    L, a, b = np.moveaxis(lab, -1, 0)
    l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3
    m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3
    s = (L - 0.0894841775 * a - 1.2914855480 * b) ** 3
    c = np.clip(np.stack([4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
                          -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
                          -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s], -1), 0, 1)
    return 255.0 * np.where(c <= 0.0031308, 12.92 * c, 1.055 * c ** (1 / 2.4) - 0.055)


def rrect(px, py, x0, y0, x1, y1, r):
    dx = np.maximum(np.maximum(x0 + r - px, px - (x1 - r)), 0.0)
    dy = np.maximum(np.maximum(y0 + r - py, py - (y1 - r)), 0.0)
    return (px >= x0) & (px <= x1) & (py >= y0) & (py <= y1) & (np.hypot(dx, dy) <= r)


def ellipse(px, py, cx, cy, rx, ry):
    return ((px - cx) / rx) ** 2 + ((py - cy) / ry) ** 2 <= 1


def seg(px, py, a, b, w):
    dx, dy = b[0] - a[0], b[1] - a[1]
    t = np.clip(((px - a[0]) * dx + (py - a[1]) * dy) / (dx * dx + dy * dy), 0, 1)
    return np.hypot(px - a[0] - t * dx, py - a[1] - t * dy) <= w


def curve(px, py, a, c, b, w, n=40):
    """A quadratic curve from a through control point c to b, `w` thick each side."""
    t = np.linspace(0, 1, n + 1)
    pts = np.stack([(1 - t) ** 2 * a[0] + 2 * (1 - t) * t * c[0] + t * t * b[0], (1 - t) ** 2 * a[1] + 2 * (1 - t) * t * c[1] + t * t * b[1]], 1)
    m = np.zeros_like(px, bool)
    for p, q in zip(pts, pts[1:]):
        m |= seg(px, py, p, q, w)
    return m


def face(px, py, cx, cy, s):
    """Closed happy eyes and a singing mouth; (cx, cy) is 3 * s above the middle of the face."""
    def at(x, y):
        return (cx + x * s, cy + y * s)
    e1 = curve(px, py, at(-16, -2), at(-10.5, -9.5), at(-5, -2), 3.0 * s)
    e2 = curve(px, py, at(5, -2), at(10.5, -9.5), at(16, -2), 3.0 * s)
    mouth = ellipse(px, py, *at(0, 8.5), 6.2 * s, 5.6 * s)
    return e1 | e2 | mouth


def snapped(v, size):
    """`v` design units moved onto a whole pixel at 48 px and below."""
    if size > 48:
        return v
    u = 64.0 / size
    return math.floor(v / u + 0.5) * u


def draw(size, full_bleed=False):
    """RGBA image `size` px square. `full_bleed`: the gradient fills the square (the badge)."""
    k = 8
    big = size * k
    c = (np.arange(big) + 0.5) * (64.0 / big)
    px, py = np.meshgrid(c, c)
    rgb = np.zeros(px.shape + (3,))
    alpha = np.zeros(px.shape)
    top, bottom = oklab(CORAL), oklab(RED)

    def paint(mask, color):
        color = np.broadcast_to(color, px.shape + (3,))
        rgb[mask] = color[mask]
        alpha[mask] = 1.0

    def gradient(y0, y1):
        t = np.clip((py - y0) / (y1 - y0), 0, 1)[..., None]
        return srgb(top + (bottom - top) * t)

    if full_bleed:
        # Cut to a circle (Discord's card): the face alone, centered and inside it.
        paint(np.ones_like(px, bool), gradient(0, 64))
        paint(face(px, py, 32, 32, 1.15), WHITE)
    else:
        x0, y0 = snapped(SCREEN_X0, size), snapped(SCREEN_Y0, size)
        x1, y1 = 64 - x0, 64 - y0
        paint(rrect(px, py, x0, y0, x1, y1, RADIUS), gradient(y0, y1))
        s = (x1 - x0) / 54
        paint(face(px, py, 32, 32 - 3 * s, s), WHITE)

    # Averaged down with the colour weighted by coverage (premultiplied), so edges don't darken.
    pre = np.concatenate([rgb * alpha[..., None], alpha[..., None]], 2).reshape(size, k, size, k, 4).mean((1, 3))
    a = pre[..., 3]
    out = np.zeros((size, size, 4))
    cov = a > 0
    out[cov, :3] = pre[cov, :3] / a[cov, None]
    out[..., 3] = a * 255.0
    out = np.round(np.clip(out, 0, 255)).astype(np.uint8)
    out[..., :3] = np.maximum(out[..., :3], FLOOR)
    out[out[..., 3] == 0] = (1, 1, 1, 0)
    return Image.fromarray(out, "RGBA")


def bmp_entry(img):
    """An ICO entry as a 32-bit bitmap with its AND mask (a set bit: transparent), rows bottom up."""
    w = img.width
    px = np.asarray(img)
    header = struct.pack("<IiiHHIIiiII", 40, w, 2 * w, 1, 32, 0, 0, 0, 0, 0, 0)
    colors = px[::-1][..., [2, 1, 0, 3]].tobytes()
    stride = (w + 31) // 32 * 4
    mask = bytearray()
    for row in px[::-1]:
        bits = bytearray(stride)
        for x in range(w):
            if row[x][3] == 0:
                bits[x // 8] |= 0x80 >> (x % 8)
        mask += bits
    return header + colors + bytes(mask)


def png_entry(img):
    buf = io.BytesIO()
    img.save(buf, "PNG")
    return buf.getvalue()


def write_ico(path, frames):
    """Bitmaps up to 48 px (older Windows parts read only those), PNG above."""
    sizes = sorted(frames)
    entries = [bmp_entry(frames[s]) if s <= 48 else png_entry(frames[s]) for s in sizes]
    out = bytearray(struct.pack("<HHH", 0, 1, len(sizes)))
    offset = 6 + 16 * len(sizes)
    for s, e in zip(sizes, entries):
        out += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(e), offset)
        offset += len(e)
    for e in entries:
        out += e
    with open(path, "wb") as f:
        f.write(out)


def main():
    icon = os.path.join(ROOT, "assets", "icon")
    frames = {s: draw(s) for s in [16, 24, 32, 48, 64, 128, 256]}
    frames[256].save(os.path.join(icon, "icon.png"))
    frames[16].save(os.path.join(icon, "icon-macos-16.png"))
    write_ico(os.path.join(icon, "icon.ico"), frames)
    draw(128, full_bleed=True).convert("RGB").save(os.path.join(ROOT, "site", "badge", "classic.png"))


if __name__ == "__main__":
    main()
