"""Genera el arte del tema Caballero. Uso: python3 arte.py <carpeta_del_tema>"""
import json, math, random, sys
from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(sys.argv[1])
for d in ("fondo/capas", "sprites", "interfaz"):
    (OUT / d).mkdir(parents=True, exist_ok=True)

W, H = 384, 216
CLEAR = (0, 0, 0, 0)

def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) + (255,)

SKIES = {
    "manana": dict(sky="6fa8dc 8cc0e4 aad5e8 cfe6e4 f4e6c8", far="8ea6c4", near="66809f",
                   stone="a8a29a 8b857f 6d6866 c6c0b4", ground="9a8c74 847760 b0a288",
                   cloud="ffffff dceaf2", orb="fff4c0"),
    "tarde": dict(sky="3f3d78 7a4f8c b9607e e8825f f6b765", far="7d5a86", near="56416d",
                  stone="a07d78 846266 654a56 c29a8a", ground="8a6459 735049 a37a68",
                  cloud="f6b58a d9808a", orb="ffd27a"),
    "noche": dict(sky="0e1230 141a40 1c2552 263263 344275", far="2b3661", near="1f2849",
                  stone="4a4f6e 3a3e5b 2b2e47 60668a", ground="35374f 2a2c41 43466a",
                  cloud="3b4570 2e365c", orb="e8ecff"),
}
# hierba: base, sombra, luz, flor | agua: base, fondo, brillo
GRASS = dict(manana="6a9a4a 527c3c 8dbb5c f4e27a", tarde="6d7a46 555f3c 93964f f2a46a", noche="2c4a48 223a3c 3d625a 8a96c8")
WATER = dict(manana="4c8fc0 39719f b4e0f0", tarde="6a5590 50406f f2a878", noche="233766 182750 8ea4e0")
BAYER = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))

def layer():
    im = Image.new("RGBA", (W, H), CLEAR)
    return im, ImageDraw.Draw(im)

def sky(p, night):
    im, d = layer()
    cols = [rgb(c) for c in p["sky"].split()]
    for y in range(H):
        t = min(y / 150, 1) * (len(cols) - 1)
        i = min(int(t), len(cols) - 2)
        f = max(0, min(1, (t - i - 0.5) * 2))
        for x in range(W):
            im.putpixel((x, y), cols[i + 1] if f > (BAYER[y % 4][x % 4] + .5) / 16 else cols[i])
    orb = rgb(p["orb"])
    if night:
        r = random.Random(7)
        for _ in range(130):
            d.point((r.randrange(W), r.randrange(100)), fill=rgb(r.choice(["ffffff", "9fb0e8", "6f7cb8"])))
        d.ellipse((300, 18, 320, 38), fill=orb)
        d.ellipse((294, 14, 312, 32), fill=cols[0])
    else:
        y = 22 if p["orb"] == "fff4c0" else 72
        d.ellipse((296, y, 318, y + 22), fill=orb)
    return im

def clouds(p):
    im, d = layer()
    light, shade = (rgb(c) for c in p["cloud"].split())
    for x, y, s in ((30, 30, 1.0), (132, 52, .7), (228, 26, .85), (340, 58, .6)):
        parts = ((0, 4, 26, 14), (10, -2, 34, 14), (24, 3, 52, 14))
        for dx, col in ((2, shade), (0, light)):
            for x0, y0, x1, y1 in parts:
                d.ellipse((x + x0 * s, y + y0 * s + dx, x + x1 * s, y + y1 * s + dx), fill=col)
    return im

def mountains(p):
    im, d = layer()
    for key, base, amp, seed in (("far", 104, 34, 3), ("near", 128, 24, 11)):
        r = random.Random(seed)
        pts, x, up = [(0, H)], 0, False
        while x <= W + 40:
            pts.append((x, base - (r.randint(amp // 2, amp) if up else r.randint(0, amp // 4))))
            x += r.randint(22, 40)
            up = not up
        d.polygon(pts + [(W + 40, H)], fill=rgb(p[key]))
    return im

def bricks(d, box, p, seed):
    base, mid, dark, hi = (rgb(c) for c in p["stone"].split())
    x0, y0, x1, y1 = box
    d.rectangle(box, fill=base)
    r = random.Random(seed)
    for row, y in enumerate(range(y0, y1 + 1, 7)):
        d.line((x0, min(y + 6, y1), x1, min(y + 6, y1)), fill=dark)
        for x in range(x0 - (row % 2) * 7, x1, 14):
            if x0 < x:
                d.line((x, y, x, min(y + 6, y1)), fill=dark)
            if r.random() < .18:
                d.rectangle((max(x + 1, x0), y, min(x + 13, x1), min(y + 5, y1)), fill=r.choice([mid, hi]))
    d.line((x0, y0, x0, y1), fill=hi)
    d.line((x1, y0, x1, y1), fill=dark)

def battlements(d, x0, x1, y, p, seed):
    for i, x in enumerate(range(x0, x1 - 6, 16)):
        bricks(d, (x, y - 9, x + 9, y), p, seed + i)

def window(d, x, y, night):
    d.rectangle((x, y + 3, x + 6, y + 14), fill=rgb("f6b84a" if night else "2a2533"))
    d.rectangle((x + 1, y + 1, x + 5, y + 3), fill=rgb("f6b84a" if night else "2a2533"))
    d.line((x + 3, y + 1, x + 3, y + 14), fill=rgb("4a3530"))

def castle(p, night):
    im, d = layer()
    bricks(d, (0, 112, W - 1, 168), p, 1)
    battlements(d, 4, W, 112, p, 20)
    for i, (x, top) in enumerate(((18, 70), (316, 70))):
        bricks(d, (x, top, x + 50, 168), p, 40 + i)
        d.rectangle((x - 4, top - 4, x + 54, top + 2), fill=rgb(p["stone"].split()[2]))
        d.polygon(((x - 6, top - 5), (x + 25, top - 40), (x + 56, top - 5)), fill=rgb("7c2f3c" if not night else "4a1f34"))
        d.polygon(((x + 25, top - 40), (x + 56, top - 5), (x + 25, top - 5)), fill=rgb("5d2230" if not night else "361627"))
        window(d, x + 22, top + 14, night)
        window(d, x + 22, top + 48, night)
    bricks(d, (154, 88, 230, 168), p, 60)
    battlements(d, 154, 236, 88, p, 70)
    d.ellipse((174, 118, 210, 154), fill=rgb(p["stone"].split()[2]))
    d.rectangle((174, 136, 210, 168), fill=rgb(p["stone"].split()[2]))
    d.ellipse((178, 122, 206, 150), fill=rgb("241b22"))
    d.rectangle((178, 136, 206, 168), fill=rgb("241b22"))
    for x in range(182, 206, 6):
        d.line((x, 126, x, 160), fill=rgb("6b5a50"))
    for y in (134, 144, 154):
        d.line((179, y, 205, y), fill=rgb("6b5a50"))
    for x in (100, 278):
        window(d, x, 128, night)
    return im

def bank(d, p, name, y0, y1, seed):
    base, dark, hi, flower = (rgb(c) for c in GRASS[name].split())
    d.rectangle((0, y0, W, y1), fill=base)
    r = random.Random(seed)
    for _ in range((y1 - y0) * 22):
        x, y = r.randrange(W), r.randrange(y0 + 2, y1 + 1)
        d.line((x, y, x, y - r.randint(1, 2)), fill=r.choice([dark, hi]))
    for _ in range(26):
        x, y = r.randrange(W), r.randrange(y0 + 2, y1)
        d.point((x, y), fill=flower)
        d.point((x, y + 1), fill=dark)
    for x in range(0, W, 3):
        d.line((x, y0 - r.randint(0, 2), x, y0), fill=base)

def courtyard(p, name):
    im, d = layer()
    stone_dark, stone_hi = rgb(p["stone"].split()[2]), rgb(p["stone"].split()[3])
    water, deep, _ = (rgb(c) for c in WATER[name].split())
    bank(d, p, name, 170, 181, 5)
    d.rectangle((0, 182, W, 204), fill=water)
    d.rectangle((0, 182, W, 185), fill=deep)
    bank(d, p, name, 205, H - 1, 9)
    r = random.Random(13)
    for edge in (182, 204):
        for x in range(0, W, 9):
            w = r.randint(4, 8)
            d.ellipse((x, edge - 2, x + w, edge + 2), fill=stone_dark)
            d.line((x + 1, edge - 2, x + w - 2, edge - 2), fill=stone_hi)
    for x, y in ((46, 193), (61, 197), (318, 191)):
        d.ellipse((x, y, x + 9, y + 3), fill=rgb(GRASS[name].split()[2]))
        d.point((x + 4, y), fill=rgb(GRASS[name].split()[3]))
    for x in (8, 14, 97, 283, 366, 372):
        d.line((x, 186, x, 175), fill=rgb(GRASS[name].split()[1]))
        d.rectangle((x, 173, x + 1, 177), fill=rgb("6b4632"))
    wood = [rgb(c) for c in (("8a6042", "6b4632", "3f2b24") if name != "noche" else ("4d3f4a", "3b303c", "251e28"))]
    d.polygon(((178, 169), (206, 169), (216, H), (168, H)), fill=wood[0])
    for y in range(172, H, 5):
        d.line((178 - (y - 169) * 10 // 47, y, 206 + (y - 169) * 10 // 47, y), fill=wood[1])
    for a, b in ((178, 168), (206, 216)):
        d.line((a, 169, b, H), fill=wood[2], width=2)
        for y in (174, 190, 208):
            x = a + (b - a) * (y - 169) // 47
            d.rectangle((x - 1, y - 7, x + 1, y), fill=wood[2])
    return im

def ripples(name, frame):
    im, d = layer()
    glint = rgb(WATER[name].split()[2])
    r = random.Random(21)
    for _ in range(70):
        x, y, w = r.randrange(W), r.randrange(187, 201), r.randint(3, 9)
        phase = r.randrange(4)
        x += (0, 1, 2, 1)[(frame + phase) % 4]
        if (frame + phase) % 4 != 3 and not (162 < x + w and x < 220):
            d.line((x, y, x + w, y), fill=glint)
    return im

def banners_torches(p, night, frame):
    im, d = layer()
    for x in (122, 256):
        d.line((x - 2, 118, x + 16, 118), fill=rgb("3a2a22"), width=2)
        sway = (0, 1, 0, -1)[frame]
        d.polygon(((x, 120), (x + 14, 120), (x + 14 + sway, 148), (x + 7 + sway, 142), (x + sway, 148)), fill=rgb("8e2f3f" if not night else "5b2238"))
        d.rectangle((x + 5, 126, x + 9, 132), fill=rgb("e3b04b"))
    for x in (164, 219):
        d.rectangle((x, 134, x + 2, 144), fill=rgb("4a3530"))
        d.rectangle((x - 1, 132, x + 3, 134), fill=rgb("2a2533"))
        if night:
            tip = (125, 123, 126, 124)[frame]
            d.polygon(((x - 2, 131), (x + 1 + (frame % 2), tip), (x + 4, 131)), fill=rgb("f08a2c"))
            d.rectangle((x, 128, x + 2, 131), fill=rgb("ffd86b"))
    return im

for name, p in SKIES.items():
    night = name == "noche"
    parts = [("1-cielo", sky(p, night)), ("2-nubes", clouds(p)), ("3-montanas", mountains(p)),
             ("4-castillo", castle(p, night)), ("5-patio", courtyard(p, name))]
    frames = []
    for n, im in parts:
        im.save(OUT / f"fondo/capas/{name}-{n}.png")
    anim = Image.new("RGBA", (W * 4, H), CLEAR)
    for f in range(4):
        fx = banners_torches(p, night, f)
        fx.alpha_composite(ripples(name, f))
        anim.paste(fx, (W * f, 0))
        full = Image.new("RGBA", (W, H), CLEAR)
        for _, im in parts:
            full.alpha_composite(im)
        full.alpha_composite(fx)
        frames.append(full)
    anim.save(OUT / f"fondo/capas/{name}-6-estandartes-antorchas.png")
    frames[0].resize((1920, 1080), Image.NEAREST).convert("RGB").save(OUT / f"fondo/{name}-1920x1080.png")

# --- Caballero 32x32 ---
INK, STEEL, LIGHT, SHADE = rgb("22303c"), rgb("9aa3b5"), rgb("dfe4ee"), rgb("5b7a8c")
RED, REDD, GOLD, BOOT, BLADE = rgb("c63d4f"), rgb("8a2a40"), rgb("ff6b6b"), rgb("4a3530"), rgb("eef3fa")

def outline(im):
    out = im.copy()
    for x in range(32):
        for y in range(32):
            if im.getpixel((x, y))[3]:
                continue
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if 0 <= x + dx < 32 and 0 <= y + dy < 32 and im.getpixel((x + dx, y + dy))[3]:
                    out.putpixel((x, y), INK)
                    break
    return out

def part():
    im = Image.new("RGBA", (32, 32), CLEAR)
    return im, ImageDraw.Draw(im)

def helmet(ox, oy, closed=False, plume=0):
    im, d = part()
    d.polygon(((ox + 1, oy), (ox - 3 - plume, oy + 1), (ox - 4 - plume, oy + 5), (ox - 1, oy + 3), (ox + 3, oy + 2)), fill=RED)
    d.rectangle((ox + 1, oy + 2, ox + 9, oy + 11), fill=STEEL)
    d.rectangle((ox + 2, oy + 1, ox + 8, oy + 2), fill=STEEL)
    d.line((ox + 3, oy + 2, ox + 3, oy + 10), fill=LIGHT)
    d.line((ox + 9, oy + 3, ox + 9, oy + 11), fill=SHADE)
    d.line((ox + 4, oy + 6, ox + 9, oy + 6), fill=INK)
    if not closed:
        d.point((ox + 6, oy + 6), fill=GOLD)
        d.point((ox + 8, oy + 6), fill=GOLD)
    d.line((ox + 6, oy + 8, ox + 6, oy + 10), fill=SHADE)
    d.line((ox + 8, oy + 8, ox + 8, oy + 10), fill=SHADE)
    return outline(im)

def head():
    im, d = part()
    d.rectangle((12, 8, 19, 15), fill=rgb("e8b48c"))
    d.rectangle((12, 7, 19, 9), fill=rgb("f0c95c"))
    d.point((15, 12), fill=rgb("5c3a21"))
    d.point((18, 12), fill=rgb("5c3a21"))
    return outline(im)

def body(dy=0, legs=0):
    im, d = part()
    d.polygon(((11, 16 + dy), (8, 26 + dy), (13, 25 + dy)), fill=REDD)
    for x, lift in ((12, max(legs, 0)), (17, max(-legs, 0))):
        d.rectangle((x, 24 + dy, x + 2, 27 + dy - lift), fill=SHADE)
        d.rectangle((x, 28 + dy - lift, x + 3, 29 + dy - lift), fill=BOOT)
    d.rectangle((11, 16 + dy, 20, 24 + dy), fill=STEEL)
    d.rectangle((13, 17 + dy, 18, 25 + dy), fill=RED)
    d.rectangle((15, 19 + dy, 16, 22 + dy), fill=GOLD)
    d.line((11, 23 + dy, 20, 23 + dy), fill=BOOT)
    d.line((12, 17 + dy, 12, 21 + dy), fill=LIGHT)
    return outline(im)

def limb(points, sword_to=None):
    im, d = part()
    if sword_to:
        hand = points[-1]
        hx, hy = hand
        tx, ty = sword_to
        vx, vy = tx - hx, ty - hy
        length = math.hypot(vx, vy)
        ux, uy = vx / length, vy / length
        nx, ny = -uy, ux

        def pt(t, s):
            return (hx + ux * t + nx * s, hy + uy * t + ny * s)

        d.line((pt(-2.2, 0), pt(1.6, 0)), fill=BOOT, width=2)
        px, py = pt(-2.6, 0)
        d.rectangle((round(px) - 1, round(py) - 1, round(px) + 1, round(py) + 1), fill=GOLD)
        d.line((pt(1.9, -2.8), pt(1.9, 2.8)), fill=GOLD, width=2)
        base = 2.7
        shoulder = base + (length - base) * 0.68
        w = 1.4
        d.polygon((pt(base, -w), pt(shoulder, -w * 0.8), pt(length, 0),
                   pt(shoulder, w * 0.8), pt(base, w)), fill=BLADE)
        d.line((pt(base + 0.5, 0), pt(length - 2.2, 0)), fill=SHADE)
    d.line(points, fill=STEEL, width=2)
    hx, hy = points[-1]
    d.rectangle((hx - 1, hy - 1, hx + 1, hy + 1), fill=SHADE)
    return outline(im)

def knight(dy=0, legs=0, arm=((20, 18), (23, 21)), sword=(29, 14), head_at=(10, None), closed=False, plume=0, extra=None, bare=False):
    im = Image.new("RGBA", (32, 32), CLEAR)
    im.alpha_composite(body(dy, legs))
    hx, hy = head_at
    if bare:
        head_im = Image.new("RGBA", (32, 32), CLEAR)
        head_im.alpha_composite(head(), (0, dy))
        im.alpha_composite(head_im)
    im.alpha_composite(helmet(hx, 5 + dy if hy is None else hy, closed, plume))
    im.alpha_composite(limb([(arm[0][0], arm[0][1] + dy), (arm[1][0], arm[1][1] + dy)], sword and (sword[0], sword[1] + dy)))
    if extra:
        extra(ImageDraw.Draw(im))
    return im

def stone(dx, spark):
    def draw(d):
        d.rectangle((23 + dx, 20, 26 + dx, 22), fill=rgb("6d6866"), outline=INK)
        if spark:
            for q in ((27, 19), (29, 21), (28, 24)):
                d.point(q, fill=rgb("ffd86b"))
    return draw

def banner(wave):
    def draw(d):
        d.line((26, 2, 26, 22), fill=BOOT)
        d.point((26, 1), fill=GOLD)
        d.polygon(((27, 3), (31, 3 + wave), (30, 7), (31, 11 - wave), (27, 11)), fill=RED, outline=REDD)
    return draw

def sparkle(n):
    def draw(d):
        for x, y in ((5, 6), (27, 9), (7, 18))[: n + 1]:
            d.line((x - 1, y, x + 1, y), fill=GOLD)
            d.line((x, y - 1, x, y + 1), fill=GOLD)
    return draw

def zzz(n):
    def draw(d):
        for i, (x, y) in enumerate(((21, 7), (24, 3), (28, 0))[: n + 1]):
            s = 2 + i // 2
            d.line((x, y, x + s, y), fill=LIGHT)
            d.line((x + s, y, x, y + s), fill=LIGHT)
            d.line((x, y + s, x + s, y + s), fill=LIGHT)
    return draw

def note(x, y):
    def draw(d):
        d.rectangle((x, y + 4, x + 2, y + 5), fill=GOLD)
        d.line((x + 2, y, x + 2, y + 4), fill=GOLD)
        d.line((x + 2, y, x + 4, y + 2), fill=GOLD)
    return draw

ANIMS = {
    "reposo": (6, [knight(dy=d, plume=p) for d, p in ((0, 0), (0, 0), (1, 1), (1, 1))]),
    "trabajando": (8, [knight(arm=((20, 18), (21, 21)), sword=(31, 16), extra=stone(x, s)) for x, s in ((-1, 0), (1, 1), (3, 0), (1, 1))]),
    "permiso": (6, [knight(arm=((20, 18), (25, 17)), sword=None, extra=banner(w)) for w in (0, 1, 2, 1)]),
    "terminado": (8, [knight(dy=d, legs=0, arm=((20, 17), (23, 13)), sword=(26, 3 if d == 0 else 1), extra=sparkle(n) if n >= 0 else None)
                      for d, n in ((1, -1), (-1, 0), (-2, 1), (-1, 2))]),
    "error": (8, [knight(head_at=at, arm=((20, 18), (22, 23)), sword=(29, 28), bare=b, closed=True)
                  for at, b in (((10, 5), False), ((13, 3), True), ((18, 12), True), ((20, 18), True))]),
    "dormido": (6, [knight(dy=2, arm=((20, 18), (22, 22)), sword=(29, 26), closed=True, extra=zzz(n)) for n in (0, 1, 2, 2)]),
    "musica": (8, [knight(dy=d, legs=l, plume=p, extra=note(x, y)) for d, l, p, x, y in
                   ((0, 2, 0, 24, 6), (1, 0, 1, 25, 4), (0, -2, 0, 2, 8), (1, 0, 1, 3, 6))]),
}

PALETTE = {
    "ink": "22303c", "surface": "2f4858", "panel": "3d5a6c", "muted": "5b7a8c",
    "steel": "9aa3b5", "light": "dfe4ee", "accent": "ff6b6b", "red": "ff6b6b",
    "redDark": "8a2a40", "boot": "4a3530", "blade": "eef3fa", "skin": "e8b48c",
    "hair": "f0c95c", "eye": "5c3a21", "stone": "6d6866", "glow": "ffd86b",
}
INTERFACE = {
    "notch": "interfaz/notch.png", "panel": "interfaz/panel.png",
    "button": "interfaz/boton.png", "buttonPressed": "interfaz/boton-pulsado.png",
}
FONT = {
    "regular": "fuente/pixelify-sans-latin-400-normal.woff2",
    "bold": "fuente/pixelify-sans-latin-700-normal.woff2",
}
theme = {"id": "caballero", "name": {"es": "Caballero", "en": "Knight"}, "author": "Yelmo", "license": "CC-BY-SA-4.0",
         "frame": [32, 32], "palette": {k: "#" + v for k, v in PALETTE.items()}, "interface": INTERFACE, "font": FONT,
         "animations": {}, "wallpaper": {k: f"fondo/{k}-1920x1080.png" for k in SKIES}}
preview = []
for name, (fps, frames) in ANIMS.items():
    sheet = Image.new("RGBA", (32 * len(frames), 32), CLEAR)
    for i, f in enumerate(frames):
        sheet.paste(f, (32 * i, 0))
    sheet.save(OUT / f"sprites/{name}.png")
    theme["animations"][name] = {"file": f"sprites/{name}.png", "frames": len(frames), "fps": fps}
    preview.append(sheet)

# --- Interfaz: paneles 9-slice (borde de 8 px) ---
def panel(fill, name, notch=False):
    im = Image.new("RGBA", (24, 24), CLEAR)
    d = ImageDraw.Draw(im)
    top = -4 if notch else 0
    d.rounded_rectangle((0, top, 23, 23), 4, fill=INK)
    d.rounded_rectangle((1, top + 1, 22, 22), 3, fill=GOLD)
    d.rounded_rectangle((3, top + 3, 20, 20), 2, fill=INK)
    d.rectangle((4, 0 if notch else 4, 19, 19), fill=rgb(fill))
    im.save(OUT / f"interfaz/{name}.png")

panel("2f4858", "notch", notch=True)
panel("3d5a6c", "panel")
panel("2f4858", "boton")
panel("5b7a8c", "boton-pulsado")
(OUT / "theme.json").write_text(json.dumps(theme, indent=2, ensure_ascii=False))

contact = Image.new("RGBA", (128, 32 * len(preview)), rgb("3d5a6c"))
for i, s in enumerate(preview):
    contact.alpha_composite(s, (0, 32 * i))
contact.resize((128 * 6, contact.height * 6), Image.NEAREST).save("/tmp/caballero.png")
m = Image.new("RGB", (W * 2, H * 6))
for i, k in enumerate(SKIES):
    m.paste(Image.open(OUT / f"fondo/{k}-1920x1080.png").resize((W * 2, H * 2), Image.NEAREST), (0, H * 2 * i))
m.save("/tmp/fondos.png")
