#!/usr/bin/env python3
"""Generate the Tauri app icons from one simple vector-ish drawing."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ICON_DIR = ROOT / "apps" / "desktop" / "src-tauri" / "icons"
ICON_DIR.mkdir(parents=True, exist_ok=True)

SIZE = 512
MINT = (126, 240, 200, 255)
MINT_DIM = (126, 240, 200, 90)
INK = (13, 20, 30, 255)


def rounded(draw, box, radius, fill):
    draw.rounded_rectangle(box, radius=radius, fill=fill)


def make_icon() -> Image.Image:
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)

    # Background: rounded dark tile with a warm-to-cool vertical gradient.
    background = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    bg_draw = ImageDraw.Draw(background)
    for y in range(SIZE):
        t = y / (SIZE - 1)
        color = (
            int(14 + 12 * t),
            int(22 + 18 * t),
            int(34 + 30 * t),
            255,
        )
        bg_draw.line([(0, y), (SIZE, y)], fill=color)
    mask = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(mask).rounded_rectangle((16, 16, SIZE - 16, SIZE - 16), radius=112, fill=255)
    image.paste(background, (0, 0), mask)

    # Soft mint glow behind the controller.
    glow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    glow_draw = ImageDraw.Draw(glow)
    glow_draw.ellipse((96, 170, 416, 430), fill=(126, 240, 200, 70))
    glow = glow.filter(ImageFilter.GaussianBlur(42))
    image = Image.alpha_composite(image, Image.composite(glow, Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0)), mask))
    draw = ImageDraw.Draw(image)

    # Controller silhouette: wide centre body, two rounded grips.
    draw.ellipse((78, 258, 214, 424), fill=MINT)
    draw.ellipse((298, 258, 434, 424), fill=MINT)
    rounded(draw, (94, 150, 418, 322), 84, MINT)
    # Cover the middle so the silhouette reads as one body.
    rounded(draw, (138, 166, 374, 306), 70, MINT)

    # D-pad (left) and face buttons (right).
    rounded(draw, (156, 214, 204, 232), 9, INK)
    rounded(draw, (170, 198, 190, 248), 9, INK)
    for cx, cy in ((326, 194), (360, 220), (326, 246), (292, 220)):
        r = 17
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=INK)
        r2 = 8
        draw.ellipse((cx - r2, cy - r2, cx + r2, cy + r2), fill=(126, 240, 200, 190))

    # Sticks.
    for cx, cy in ((190, 278), (322, 278)):
        draw.ellipse((cx - 27, cy - 27, cx + 27, cy + 27), fill=(22, 34, 48, 255))
        draw.ellipse((cx - 15, cy - 15, cx + 15, cy + 15), fill=(160, 205, 255, 255))

    # Small shoulder highlights.
    rounded(draw, (146, 136, 244, 160), 12, MINT_DIM)
    rounded(draw, (268, 136, 366, 160), 12, MINT_DIM)

    return image


def main() -> None:
    icon = make_icon()
    icon.resize((256, 256), Image.LANCZOS).save(ICON_DIR / "128x128@2x.png")
    icon.resize((128, 128), Image.LANCZOS).save(ICON_DIR / "128x128.png")
    icon.resize((32, 32), Image.LANCZOS).save(ICON_DIR / "32x32.png")
    icon.save(
        ICON_DIR / "icon.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    icon.resize((512, 512), Image.LANCZOS).save(ICON_DIR / "icon.png")
    print(f"wrote icons to {ICON_DIR}")


if __name__ == "__main__":
    main()
