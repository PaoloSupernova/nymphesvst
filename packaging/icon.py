"""Draws the launcher's icon: icon.png, icon.ico and icon.icns. Needs Pillow."""
import math
import pathlib
from PIL import Image, ImageDraw

N = 2048
img = Image.new("RGBA", (N, N))
d = ImageDraw.Draw(img)
d.rounded_rectangle((N * 0.05, N * 0.05, N * 0.95, N * 0.95), N * 0.2, fill=(28, 31, 41))
c, r = N / 2, N * 0.38
for i in range(8):
    a = i * math.tau / 8
    long, wide = (r, r * 0.17) if i % 2 == 0 else (r * 0.55, r * 0.12)
    dx, dy, nx, ny = math.sin(a), -math.cos(a), math.cos(a), math.sin(a)
    d.polygon([(c + dx * long, c + dy * long), (c + nx * wide, c + ny * wide), (c - nx * wide, c - ny * wide)], fill=(255, 180, 84))
d.ellipse((c - r * 0.24, c - r * 0.24, c + r * 0.24, c + r * 0.24), fill=(255, 180, 84))
out = pathlib.Path(__file__).parent.parent / "apps/launcher/assets"
big = img.resize((1024, 1024), Image.LANCZOS)
big.resize((256, 256), Image.LANCZOS).save(out / "icon.png")
big.save(out / "icon.ico", sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])
big.save(out / "icon.icns")
