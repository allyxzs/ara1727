#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#f87171"
NAME = "ara1727 · Volleyball Rotation Lab"
SLOGAN = 'Spin the rotation, see every overlap before the whistle.'
METRICS = ['rotation 4', '5-1 system', 'W receive']
VARIANT = "wheel"

def font(size, bold=True):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/truetype/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def hexrgb(h):
    return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))

def frame(t):
    img = Image.new("RGB", (1200, 675), (8, 12, 24))
    d = ImageDraw.Draw(img, "RGBA")
    acc = hexrgb(ACCENT)
    for i in range(24):
        d.ellipse([880 - i * 6, -260 + i * 4, 1420 - i * 6, 280 - i * 4], fill=acc + (7,))
    d.rounded_rectangle([48, 44, 1152, 631], 28, fill=(17, 25, 45, 235), outline=(255, 255, 255, 40), width=2)
    d.text((84, 76), NAME, font=font(46), fill=(240, 245, 255))
    d.text((84, 136), SLOGAN, font=font(25, False), fill=(168, 184, 216))
    for i, m in enumerate(METRICS):
        x = 84 + i * 300
        d.rounded_rectangle([x, 186, x + 272, 240], 27, outline=acc + (190,), width=2, fill=(255, 255, 255, 14))
        d.text((x + 22, 200), m, font=font(23), fill=acc)
    # hero motif
    hx, hy, hw, hh = 84, 272, 640, 300
    d.rounded_rectangle([hx, hy, hx + hw, hy + hh], 20, fill=(12, 18, 34), outline=(255, 255, 255, 46), width=2)
    if VARIANT in ("sandnet", "pairs"):
        d.rectangle([hx, hy, hx + hw, hy + hh], fill=(92, 63, 28))
        for x in range(hx + 20, hx + hw, 44):
            d.line([x, hy, x - 30, hy + hh], fill=(255, 255, 255, 26), width=3)
        d.rectangle([hx + hw // 2 - 4, hy, hx + hw // 2 + 4, hy + hh], fill=acc)
        for (fx, fy) in [(0.24, 0.32), (0.36, 0.66), (0.64, 0.36), (0.78, 0.64)]:
            cx, cy = hx + fx * hw, hy + fy * hh
            d.ellipse([cx - 15, cy - 15, cx + 15, cy + 15], fill=acc, outline=(255, 255, 255), width=3)
        wx = hx + 40 + (t * 46) % 220
        d.text((wx, hy + 22), ">>> wind", font=font(26), fill=(255, 255, 255))
    elif VARIANT == "wheel":
        cx, cy, r = hx + hw // 2, hy + hh // 2, 108
        d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=acc, width=4)
        import math
        for i in range(6):
            ang = math.radians(60 * i - 90 + t * 12)
            x, y = cx + r * math.cos(ang), cy + r * math.sin(ang)
            d.ellipse([x - 27, y - 27, x + 27, y + 27], fill=acc if i == t % 6 else (22, 32, 56), outline=acc, width=3)
            d.text((x - 8, y - 15), str(i + 1), font=font(28), fill=(16, 19, 28) if i == t % 6 else (255, 255, 255))
        d.text((cx - 16, cy - 26), "R", font=font(44), fill=acc)
    elif VARIANT == "hardwood":
        d.rectangle([hx, hy, hx + hw, hy + hh], fill=(61, 42, 18))
        d.rectangle([hx + 24, hy + 24, hx + hw - 24, hy + hh - 24], outline=(245, 231, 200), width=4)
        d.rectangle([hx + hw // 2 - 90, hy + 24, hx + hw // 2 + 90, hy + 150], outline=(245, 231, 200), width=4)
        d.ellipse([hx + hw // 2 - 58, hy + 96, hx + hw // 2 + 58, hy + 212], outline=(245, 231, 200), width=4)
        d.ellipse([hx + hw // 2 - 18, hy + 44, hx + hw // 2 + 18, hy + 80], outline=acc, width=6)
        pts = [(hx + 90, hy + 250), (hx + 220, hy + 180), (hx + 330, hy + 105), (hx + 450, hy + 150), (hx + hw // 2, hy + 62)]
        for i in range(len(pts) - 1):
            d.line([pts[i], pts[i + 1]], fill=acc, width=6)
        px, py = pts[min(t, len(pts) - 1)]
        d.ellipse([px - 14, py - 14, px + 14, py + 14], fill=acc, outline=(255, 255, 255), width=3)
    else:  # heat
        labs = ["corner 3", "paint", "rim", "mid", "arc 3", "corner 3"]
        cols = [(250, 204, 21), (251, 146, 60), (248, 113, 113), (56, 189, 248), acc, (250, 204, 21)]
        for i in range(6):
            x = hx + 18 + (i % 3) * ((hw - 36) // 3)
            y = hy + 18 + (i // 3) * ((hh - 36) // 2)
            w, h = (hw - 54) // 3, (hh - 54) // 2
            d.rounded_rectangle([x, y, x + w, y + h], 16, fill=cols[i], outline=(255, 255, 255, 160) if i == t % 6 else None, width=4)
            d.text((x + 18, y + h // 2 - 16), labs[i], font=font(26), fill=(13, 19, 34))
    # result card
    rx = 760
    d.rounded_rectangle([rx, 272, 1116, 572], 20, fill=(9, 14, 27), outline=(255, 255, 255, 40), width=2)
    d.text((rx + 28, 296), "RESULT", font=font(21), fill=(150, 168, 205))
    d.text((rx + 28, 330), METRICS[0], font=font(40), fill=acc)
    for i in range(5):
        y = 410 + i * 30
        w = 120 + ((i * 67 + t * 31) % 180)
        d.rounded_rectangle([rx + 28, y, rx + 28 + w, y + 14], 7, fill=acc + (200 - i * 26,))
    d.text((84, 592), "127.0.0.1:17270 · EN / PT / ES · local-first", font=font(22, False), fill=(126, 146, 186))
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(2).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(t) for t in range(8)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=420, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
