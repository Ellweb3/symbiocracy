"""Caption overlays (1920x960 RGBA) for compose.sh. Usage: python3 captions.py OUT_DIR"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

here = Path(__file__).resolve().parent
fonts = here.parent.parent / "game" / "assets"
bold = lambda s: ImageFont.truetype(str(fonts / "pt-Bold.ttf"), s)
reg = lambda s: ImageFont.truetype(str(fonts / "pt-Regular.ttf"), s)
INK, MUTED, ACCENT = (29, 28, 26, 255), (107, 102, 92, 255), (14, 94, 91, 255)
TEXT = {
    "en": ("Power on one pillar", "a leader, a party, one AI",
           "Power on many, bonded", "sortition · audits · mandates that expire",
           "Same concrete. Same blow."),
    "ru": ("Власть на одной опоре", "вождь, партия, один ИИ",
           "Власть на многих опорах", "жребий · аудит · мандаты со сроком",
           "Тот же бетон. Тот же удар."),
}
out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)

def centered(d, x, y, text, font, fill):
    w = d.textlength(text, font=font)
    d.text((x - w / 2, y), text, font=font, fill=fill)

for lang, (l1, l2, r1, r2, end) in TEXT.items():
    im = Image.new("RGBA", (1920, 960), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    for x, a, b in ((480, l1, l2), (1440, r1, r2)):
        centered(d, x, 92, a, bold(56), INK)
        centered(d, x, 164, b, reg(34), MUTED)
    im.save(out / f"labels-{lang}.png")
    im = Image.new("RGBA", (1920, 960), (0, 0, 0, 0))
    centered(ImageDraw.Draw(im), 960, 812, end, bold(64), ACCENT)
    im.save(out / f"end-{lang}.png")
