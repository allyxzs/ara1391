#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: violet-horizon dashboard, horizontal scenario
timeline hero with clickable nodes, chapter detail and summary cards.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
VIOLET = (139, 92, 246)
LILAC = (232, 121, 249)
DEEP = (18, 7, 34)

SCENARIOS = [
    (2028, "The Quiet Grid", 4.20, 7.65),
    (2032, "Cities That Breathe", 5.60, 9.20),
    (2038, "The Long Classroom", 4.80, 6.90),
    (2045, "Ocean Ledgers", 8.10, 10.00),
    (2055, "Archive of Tomorrows", 3.00, 6.85),
]


def font(size, bold=False):
    path = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
            else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), DEEP)
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):  # violet horizon glow rising from the bottom
        glow = max(0.0, (y / H - 0.45)) / 0.55
        d.line([(0, y), (W, y)],
               fill=lerp(DEEP, (76, 29, 149), glow * 0.75))
    d.ellipse([-220, -260, 380, 300], fill=VIOLET + (60,))
    d.ellipse([860, -200, 1400, 320], fill=LILAC + (45,))
    # horizon arc
    d.arc([80, 330, 1120, 980], start=180, end=360, fill=LILAC + (110,), width=4)
    # top bar pills
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 18),
                        outline=(255, 255, 255, 50))
    d.text((72, 50), "ARA 1391 · Guide to Possible Futures",
           font=font(25, True), fill=(245, 240, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28,
                            fill=VIOLET if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True),
               fill=(30, 7, 51) if i == 0 else (233, 213, 255))
    d.text((52, 116), "Scenario timeline · storyline chapters",
           font=font(30, True), fill=(250, 245, 255))
    # hero panel: horizontal timeline of scenarios
    d.rounded_rectangle([48, 172, 1152, 470], 32, fill=(255, 255, 255, 16),
                        outline=(255, 255, 255, 55), width=2)
    x0, x1, yline = 130, 1070, 322
    years = [s[0] for s in SCENARIOS]
    span = max(years) - min(years)
    # gradient line segments
    for i in range(60):
        a = x0 + (x1 - x0) * i / 60
        b = x0 + (x1 - x0) * (i + 1) / 60
        d.line([(a, yline), (b, yline)], fill=lerp((109, 40, 217), LILAC, i / 60),
               width=7)
    sel = min(len(SCENARIOS) - 1, int(t * len(SCENARIOS)))
    for i, (year, title, tension, richness) in enumerate(SCENARIOS):
        x = x0 + (x1 - x0) * (year - min(years)) / span
        r = 24 if i == sel else 16
        pulse = int(6 * (0.5 + 0.5 * math.sin(t * 12))) if i == sel else 0
        d.ellipse([x - r - pulse, yline - r - pulse, x + r + pulse, yline + r + pulse],
                  fill=(LILAC if i == sel else VIOLET) + (70,))
        d.ellipse([x - r, yline - r, x + r, yline + r],
                  fill=LILAC if i == sel else VIOLET, outline=(255, 255, 255), width=4)
        up = i % 2 == 0
        ty = yline - 118 if up else yline + 52
        d.line([(x, yline - r if up else yline + r),
                (x, ty + 62 if up else ty - 6)], fill=(196, 181, 253, 180), width=3)
        d.text((x, ty), str(year), font=font(27, True), anchor="ma",
               fill=(255, 255, 255))
        d.text((x, ty + 34), title, font=font(17, i == sel), anchor="ma",
               fill=(240, 171, 252) if i == sel else (216, 199, 245))
    # selected chapter detail + summary cards
    year, title, tension, richness = SCENARIOS[sel]
    d.rounded_rectangle([48, 496, 700, 702], 28, fill=(255, 255, 255, 16),
                        outline=(255, 255, 255, 50), width=2)
    d.text((80, 520), f"Chapter {sel + 1} · {title} ({year})",
           font=font(24, True), fill=(255, 255, 255))
    for j, (lab, val, col) in enumerate(
            [("TENSION", tension, VIOLET), ("RICHNESS", richness, LILAC)]):
        y = 566 + j * 64
        d.text((80, y), lab, font=font(18, True), fill=col)
        d.text((80, y + 24), f"{val:.2f}", font=font(34, True), fill=(255, 255, 255))
        d.rounded_rectangle([230, y + 30, 660, y + 50], 10, fill=(255, 255, 255, 35))
        d.rounded_rectangle([230, y + 30, 230 + 430 * val / 10, y + 50], 10, fill=col)
    cards = [("SCENARIOS", "5"), ("MEAN TENSION", "5.14"), ("FARTHEST", "2055")]
    for i, (lab, val) in enumerate(cards):
        y = 496 + i * 72
        d.rounded_rectangle([732, y, 1152, y + 60], 24, fill=(139, 92, 246, 45),
                            outline=(167, 139, 250, 130), width=2)
        d.text((762, y + 18), lab, font=font(18, True), fill=(196, 181, 253))
        d.text((1122, y + 10), val, font=font(32, True), anchor="ra",
               fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.65).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=220, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
