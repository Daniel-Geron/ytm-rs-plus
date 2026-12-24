"""ytm-rs-plus's app icon: a singing screen (closed happy eyes, an open "o" mouth) with a
music note badge on its corner, coral at the top shading into red, in the style of the
user's other native apps.

Drawn from shapes at 8x and averaged down at every size, so even 16 px stays crisp.
Writes assets/icon/icon.ico, icon.png, icon-macos-16.png and site/badge/classic.png.
Then run `cargo test --locked -- --ignored regenerate_the_bundle_icon` for icon-macos.png.

    python assets/icon/make_icon.py
"""

import io
import os
import struct

import numpy as np
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CORAL = np.array((0xFF, 0x6A, 0x4D), float)
RED = np.array((0xE8, 0x17, 0x3A), float)
WHITE = np.array((255.0, 255.0, 255.0))
# The red icons keep green and blue above 0 (appicon.rs, the_red_icons_have_no_zero_green_or_blue).
FLOOR = 1


def rrect(px, py, x0, y0, x1, y1, r):
    dx = np.maximum(np.maximum(x0 + r - px, px - (x1 - r)), 0.0)
    dy = np.maximum(np.maximum(y0 + r - py, py - (y1 - r)), 0.0)
    return (px >= x0) & (px <= x1) & (py >= y0) & (py <= y1) & (np.hypot(dx, dy) <= r)


def circle(px, py, cx, cy, r):
    return np.hypot(px - cx, py - cy) <= r


def ellipse(px, py, cx, cy, rx, ry, ang=0.0):
    a = np.radians(ang)
    x, y = px - cx, py - cy
    u = x * np.cos(a) + y * np.sin(a)
    v = -x * np.sin(a) + y * np.cos(a)
    return (u / rx) ** 2 + (v / ry) ** 2 <= 1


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


def note(px, py, cx, cy, s):
    """An eighth note with its head at (cx, cy), `s` its scale."""
    head = ellipse(px, py, cx, cy, 4.2 * s, 3.1 * s, -22)
    stem = seg(px, py, (cx + 3.3 * s, cy - 1.0 * s), (cx + 3.3 * s, cy - 15 * s), 1.25 * s)
    flag = curve(px, py, (cx + 3.3 * s, cy - 15 * s), (cx + 9 * s, cy - 11 * s), (cx + 7.5 * s, cy - 6 * s), 1.2 * s)
    return head | stem | flag


def face(px, py, ox=0.0, oy=0.0, s=1.0):
    """Closed happy eyes and a singing mouth, on a screen centered at (30 + ox, 35 + oy)."""
    def at(x, y):
        return (30 + (x - 30) * s + ox, 35 + (y - 35) * s + oy)
    e1 = curve(px, py, at(14.0, 33), at(19.5, 25.5), at(25.0, 33), 3.0 * s)
    e2 = curve(px, py, at(35.0, 33), at(40.5, 25.5), at(46.0, 33), 3.0 * s)
    mouth = ellipse(px, py, *at(30, 43.5), 6.2 * s, 5.6 * s)
    return e1 | e2 | mouth


def draw(size, full_bleed=False):
    """RGBA image `size` px square. `full_bleed`: the gradient fills the square (the badge)."""
    k = 8
    big = size * k
    c = (np.arange(big) + 0.5) * (64.0 / big)  # 64-unit design coordinates
    px, py = np.meshgrid(c, c)
    rgb = np.zeros(px.shape + (3,))
    alpha = np.zeros(px.shape)

    def paint(mask, color):
        color = np.broadcast_to(color, px.shape + (3,))
        rgb[mask] = color[mask]
        alpha[mask] = 1.0

    def gradient(y0, y1):
        t = np.clip((py - y0) / (y1 - y0), 0, 1)[..., None]
        return CORAL + (RED - CORAL) * t

    if full_bleed:
        # Cut to a circle (Discord's card): the face alone, centered and inside it.
        paint(np.ones_like(px, bool), gradient(0, 64))
        paint(face(px, py, 2.0, -3.0, 1.15), WHITE)
    else:
        x0, y0, x1, y1, r = 3.0, 15.0, 57.0, 61.0, 14.0
        paint(rrect(px, py, x0, y0, x1, y1, r), gradient(y0, y1))
        paint(face(px, py), WHITE)
        # The badge: a white disc on the top right corner, a red note in it.
        paint(circle(px, py, 52.5, 12.0, 10.5), WHITE)
        paint(note(px, py, 50.0, 16.5, 0.62), RED)

    # Averaged down with the colour weighted by coverage (premultiplied), so edges don't darken.
    pre = np.concatenate([rgb * alpha[..., None], alpha[..., None]], 2).reshape(size, k, size, k, 4).mean((1, 3))
    a = pre[..., 3]
    out = np.zeros((size, size, 4))
    cov = a > 0
    out[cov, :3] = pre[cov, :3] / a[cov, None]
    out[..., 3] = a * 255.0
    out = np.round(out).astype(np.uint8)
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
