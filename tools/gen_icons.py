#!/usr/bin/env python3
"""Render the Tauri app icons from the Cool Gamepad brand mark."""

from pathlib import Path

from PIL import Image, ImageDraw, ImageOps

ROOT = Path(__file__).resolve().parent.parent
LOGO = ROOT / "apps" / "desktop" / "web" / "src" / "assets" / "brand" / "cool-gamepad.webp"
ICON_DIR = ROOT / "apps" / "desktop" / "src-tauri" / "icons"
ICON_DIR.mkdir(parents=True, exist_ok=True)

SIZE = 512
TILE_INSET = 16
TILE_RADIUS = 112
SUPERSAMPLE = 4


def rounded_mask(size: int, radius: int) -> Image.Image:
    """A supersampled rounded-rectangle mask keeps the small icon edges smooth."""
    large = size * SUPERSAMPLE
    mask = Image.new("L", (large, large), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, large - 1, large - 1),
        radius=radius * SUPERSAMPLE,
        fill=255,
    )
    return mask.resize((size, size), Image.Resampling.LANCZOS)


def make_icon() -> Image.Image:
    icon = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    tile_size = SIZE - TILE_INSET * 2

    with Image.open(LOGO) as source:
        tile = ImageOps.fit(
            source.convert("RGBA"),
            (tile_size, tile_size),
            method=Image.Resampling.LANCZOS,
        )

    icon.paste(tile, (TILE_INSET, TILE_INSET), rounded_mask(tile_size, TILE_RADIUS))
    return icon


def main() -> None:
    icon = make_icon()
    icon.resize((256, 256), Image.Resampling.LANCZOS).save(ICON_DIR / "128x128@2x.png")
    icon.resize((128, 128), Image.Resampling.LANCZOS).save(ICON_DIR / "128x128.png")
    icon.resize((32, 32), Image.Resampling.LANCZOS).save(ICON_DIR / "32x32.png")
    icon.save(
        ICON_DIR / "icon.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    icon.resize((512, 512), Image.Resampling.LANCZOS).save(ICON_DIR / "icon.png")
    print(f"wrote icons to {ICON_DIR}")


if __name__ == "__main__":
    main()
