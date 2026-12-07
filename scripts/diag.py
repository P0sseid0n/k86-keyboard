"""GIF de diagnóstico: 10 quadros numerados, cores distintas, régua nas bordas e cantos marcados."""
from PIL import Image, ImageDraw, ImageFont

W, H = 240, 135
CORES = [(180, 30, 30), (200, 110, 0), (170, 150, 0), (40, 140, 40), (0, 130, 130),
         (30, 70, 180), (100, 40, 170), (170, 40, 130), (90, 90, 90), (20, 20, 20)]


def quadros(n=10, marca=""):
    f = ImageFont.truetype("arialbd.ttf", 64)
    fp = ImageFont.truetype("arialbd.ttf", 12)
    out = []
    for i in range(n):
        img = Image.new("RGB", (W, H), CORES[i % len(CORES)])
        d = ImageDraw.Draw(img)
        for x in range(0, W, 10):                      # régua em cima e embaixo
            L = 8 if x % 50 == 0 else 4
            d.line([(x, 0), (x, L)], fill=(255, 255, 255))
            d.line([(x, H - 1), (x, H - 1 - L)], fill=(255, 255, 255))
        for y in range(0, H, 10):                      # régua nas laterais
            L = 8 if y % 50 == 0 else 4
            d.line([(0, y), (L, y)], fill=(255, 255, 255))
            d.line([(W - 1, y), (W - 1 - L, y)], fill=(255, 255, 255))
        d.rectangle([0, 0, 5, 5], fill=(255, 255, 0))          # cantos: amarelo, ciano, magenta, branco
        d.rectangle([W - 6, 0, W - 1, 5], fill=(0, 255, 255))
        d.rectangle([0, H - 6, 5, H - 1], fill=(255, 0, 255))
        d.rectangle([W - 6, H - 6, W - 1, H - 1], fill=(255, 255, 255))
        d.text((W // 2, H // 2 - 6), str(i + 1), fill=(255, 255, 255), font=f, anchor="mm")
        if marca:
            d.text((W // 2, H - 18), marca, fill=(255, 255, 255), font=fp, anchor="mm")
        out.append(img)
    return out
