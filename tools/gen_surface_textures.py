import math, sys
from pathlib import Path
from PIL import Image, ImageDraw
out = Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
N = 1024
base = Image.new("RGBA", (N, N), (255, 255, 255, 0))
for i in range(4):
    for j in range(4):
        if (i + j) % 2:
            base.paste((255, 255, 255, 12), (i*256, j*256, i*256+256, j*256+256))
base.save(out / "baseplate.png")
S = N * 4; c = S / 2; W = 240; BG = 32
im = Image.new("L", (S, S), BG); g = ImageDraw.Draw(im)
def P(r, a):
    a = math.radians(a)
    return (c + S*r*math.cos(a), c + S*r*math.sin(a))
def disc(r, f):
    g.ellipse([c-S*r, c-S*r, c+S*r, c+S*r], fill=f)
R, L = .21, .41
disc(R, W)
for k in range(6):
    a = k * 60
    a_out = [P(R-.006+(L-R)*(t/60)**1.5, a-24+44*(t/60)) for t in range(61)]
    a_back = [P(R-.006+(L-R)*(t/60)**.65, a+4+16*(t/60)) for t in range(60, -1, -1)]
    g.polygon(a_out + a_back, fill=W)
disc(.168, BG); disc(.09, W); disc(.062, BG)
im = im.resize((N, N), Image.LANCZOS)
alpha = im.point(lambda v: max(0, min(255, round((v-BG)*255/(W-BG)))))
spawn = Image.new("RGBA", (N, N), (255, 255, 255, 0)); spawn.putalpha(alpha)
spawn.save(out / "spawn.png")
