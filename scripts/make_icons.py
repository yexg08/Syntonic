# genera los iconos de syntonic (la S en dos mitades)
# conserva los nombres de archivo del original para no tocar las rutas del codigo

import pathlib

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAPER, BLUE, PINK = "#F4F1EC", "#3B35E0", "#FF4F7B"
RADIUS = 116
# mitad superior de la S en un lienzo de 512 (la inferior es la misma girada)
START = (352, 148)
CURVES = [
    ((328, 114), (294, 98), (252, 98)),
    ((190, 98), (150, 132), (150, 178)),
    ((150, 222), (178, 236), (214, 246)),
]
# por debajo de 40 px el trazo va mas grueso
WIDE, SMALL_WIDE, SMALL_BELOW = 60, 72, 40


def svg(width):
    path = f"M{START[0]} {START[1]}" + "".join(
        "C" + " ".join(f"{x} {y}" for x, y in curve) for curve in CURVES
    )
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="128" height="128">
<rect width="512" height="512" rx="{RADIUS}" fill="{PAPER}"/>
<g fill="none" stroke-linecap="round" stroke-width="{width}">
<path d="{path}" stroke="{BLUE}"/>
<path d="{path}" stroke="{PINK}" transform="rotate(180 256 256)"/>
</g>
</svg>
"""


def points(steps=600):
    start = START
    for first, second, end in CURVES:
        for i in range(steps + 1):
            t = i / steps
            u = 1 - t
            yield tuple(
                u**3 * start[a] + 3 * u * u * t * first[a] + 3 * u * t * t * second[a] + t**3 * end[a]
                for a in (0, 1)
            )
        start = end


def render(size):
    scale = 4
    image = Image.new("RGBA", (512 * scale, 512 * scale), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle((0, 0, 512 * scale - 1, 512 * scale - 1), RADIUS * scale, PAPER)
    half = (SMALL_WIDE if size < SMALL_BELOW else WIDE) / 2
    for x, y in points():
        for color, px, py in ((BLUE, x, y), (PINK, 512 - x, 512 - y)):
            draw.ellipse(
                ((px - half) * scale, (py - half) * scale, (px + half) * scale, (py + half) * scale),
                color,
            )
    return image.resize((size, size), Image.LANCZOS)


(ROOT / "packaging/icons/zapfast.svg").write_text(svg(WIDE), encoding="utf-8", newline="\n")
(ROOT / "packaging/icons/zapfast-small.svg").write_text(svg(SMALL_WIDE), encoding="utf-8", newline="\n")
render(1024).save(ROOT / "packaging/macos/icon-1024.png")
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
images = [render(size) for size in sizes]
images[-1].save(
    ROOT / "packaging/windows/zapfast.ico",
    sizes=[(size, size) for size in sizes],
    append_images=images[:-1],
)
print("listo")
