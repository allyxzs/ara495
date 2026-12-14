#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) a partir da demo real.

A cena é a mesa de desenho do ARA 495: régua T no topo, folha de
especificação à esquerda com a DSL da demo e o papel vegetal à direita,
onde o fluxograma "Revisão da prancha" é traçado forma a forma até o
carimbo CONFERIDO. Requer Pillow. Uso: python3 tools/gerar_assets.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
LARG, ALT = 820, 460

MADEIRA = (58, 42, 28)
MADEIRA_CLARA = (74, 56, 38)
REGUA = (201, 174, 114)
REGUA_ESCURA = (110, 84, 38)
PAPEL = (246, 241, 222)
FOLHA = (243, 236, 215)
VERDE = (51, 82, 63)
VERDE_ESCURO = (34, 57, 44)
TINTA = (34, 48, 31)
DECISAO = (243, 233, 200)
TERMINAL = (220, 232, 216)
COBRE = (201, 138, 90)
VERMELHO = (156, 50, 38)

FONTES = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
]


def fonte(indice, tamanho):
    try:
        return ImageFont.truetype(FONTES[indice], tamanho)
    except OSError:
        return ImageFont.load_default()


MONO = lambda t: fonte(0, t)
MONO_B = lambda t: fonte(1, t)
SERIF_B = lambda t: fonte(2, t)
SERIF = lambda t: fonte(3, t)

DSL = [
    "tipo: fluxograma",
    "titulo: Revisão da prancha",
    'no A inicio "Receber o texto"',
    'no B processo "Traçar o diagrama"',
    'no C decisao "Está legível?"',
    'no D documento "Prancha em SVG"',
    'no E fim "Entregar"',
    "A -> B",
    "B -> C",
    "C -> D : sim",
    "C -> B : não, refazer",
    "D -> E",
]

# (rótulo, forma) do fluxograma da demo, de cima para baixo
FORMAS = [
    ("Receber o texto", "terminal"),
    ("Traçar o diagrama", "processo"),
    ("Está legível?", "decisao"),
    ("Prancha em SVG", "documento"),
    ("Entregar", "terminal"),
]


def texto_centro(d, cx, cy, texto, fnt, cor=TINTA):
    caixa = d.textbbox((0, 0), texto, font=fnt)
    d.text((cx - (caixa[2] - caixa[0]) / 2, cy - (caixa[3] - caixa[1]) / 2 - 1),
           texto, font=fnt, fill=cor)


def cena(passo):
    """passo: 0..len(FORMAS)+2 — formas traçadas, setas e carimbo."""
    img = Image.new("RGB", (LARG, ALT), MADEIRA)
    d = ImageDraw.Draw(img)
    for x in range(0, LARG, 92):  # veios da madeira
        d.line([(x, 0), (x - 24, ALT)], fill=MADEIRA_CLARA, width=2)

    # régua T no topo
    d.rectangle([0, 0, LARG, 40], fill=REGUA)
    d.line([(0, 40), (LARG, 40)], fill=REGUA_ESCURA, width=3)
    for x in range(0, LARG, 10):
        d.line([(x, 40), (x, 40 - (14 if x % 50 == 0 else 7))], fill=REGUA_ESCURA, width=1)
    d.rectangle([14, 6, 38, 62], fill=(178, 148, 85), outline=REGUA_ESCURA, width=2)
    d.text((52, 7), "Diagramador", font=SERIF_B(21), fill=(51, 39, 15))
    d.text((222, 13), "ARA 495", font=MONO_B(12), fill=(87, 67, 28))
    d.text((452, 12), "texto entra, prancha sai", font=SERIF(14), fill=(87, 67, 28))

    # folha de especificação
    d.rectangle([26, 66, 338, 434], fill=FOLHA, outline=(138, 124, 82), width=1)
    for y in range(94, 434, 24):
        d.line([(26, y), (338, y)], fill=(217, 210, 184), width=1)
    d.text((42, 74), "FOLHA DE ESPECIFICAÇÃO · DSL", font=MONO_B(11), fill=(107, 90, 46))
    visiveis = min(len(DSL), 3 + passo * 2)
    for i, linha in enumerate(DSL[:visiveis]):
        d.text((42, 104 + i * 24), linha, font=MONO(11.5), fill=TINTA)
    if passo <= len(FORMAS):
        y = 104 + visiveis * 24
        d.rectangle([42, y + 2, 50, y + 15], fill=VERDE)  # cursor

    # prancheta verde com régua lateral e cota
    d.rectangle([362, 60, 794, 434], fill=VERDE_ESCURO, outline=(22, 36, 27), width=2)
    d.rectangle([372, 76, 392, 418], fill=REGUA, outline=REGUA_ESCURA, width=1)
    for y in range(76, 418, 10):
        d.line([(372, y), (372 + (12 if y % 50 == 0 else 6), y)], fill=REGUA_ESCURA, width=1)
    d.line([(408, 72), (780, 72)], fill=COBRE, width=1)
    d.line([(408, 66), (408, 78)], fill=COBRE, width=1)
    d.line([(780, 66), (780, 78)], fill=COBRE, width=1)
    d.rectangle([562, 62, 626, 80], fill=VERDE_ESCURO)
    texto_centro(d, 594, 70, "340 mm", MONO(10), COBRE)

    # papel vegetal com grade milimetrada
    d.rectangle([408, 84, 780, 420], fill=PAPEL)
    for x in range(418, 780, 10):
        d.line([(x, 84), (x, 420)], fill=(185, 200, 180) if x % 50 else (147, 172, 141), width=1)
    for y in range(94, 420, 10):
        d.line([(408, y), (780, y)], fill=(185, 200, 180) if y % 50 else (147, 172, 141), width=1)
    d.rectangle([416, 92, 772, 412], outline=VERDE, width=2)
    d.text((430, 100), "Revisão da prancha", font=SERIF_B(17), fill=VERDE_ESCURO)
    d.text((430, 124), "ARA 495 · FLUXOGRAMA", font=MONO(9), fill=(90, 110, 94))

    cx, topo, passo_y = 594, 144, 50
    centros = [(cx, topo + i * passo_y + 16) for i in range(len(FORMAS))]

    # setas (incl. o retorno "não, refazer" pela esquerda)
    tracadas = min(passo, len(FORMAS))
    for i in range(tracadas - 1):
        y1, y2 = centros[i][1] + 16, centros[i + 1][1] - 16
        d.line([(cx, y1), (cx, y2)], fill=VERDE, width=2)
        d.polygon([(cx - 5, y2 - 8), (cx + 5, y2 - 8), (cx, y2)], fill=VERDE)
        if i == 2:
            d.text((cx + 10, (y1 + y2) / 2 - 6), "sim", font=MONO(10), fill=(64, 83, 74))
    if passo >= len(FORMAS):
        x = cx - 150
        y1, y2 = centros[2][1], centros[1][1]
        d.line([(cx - 108, y1), (x, y1), (x, y2), (cx - 92, y2)], fill=VERDE, width=2)
        d.polygon([(cx - 100, y2 - 5), (cx - 100, y2 + 5), (cx - 90, y2)], fill=VERDE)
        d.text((x + 6, (y1 + y2) / 2 - 16), "não,", font=MONO(10), fill=(64, 83, 74))
        d.text((x + 6, (y1 + y2) / 2 - 3), "refazer", font=MONO(9), fill=(64, 83, 74))

    for i, (rotulo, forma) in enumerate(FORMAS[:tracadas]):
        x, y = centros[i]
        w = 196 if forma != "decisao" else 216
        if forma == "terminal":
            d.rounded_rectangle([x - w / 2, y - 16, x + w / 2, y + 16], 16,
                                fill=TERMINAL, outline=VERDE, width=2)
        elif forma == "decisao":
            d.polygon([(x, y - 24), (x + w / 2, y), (x, y + 24), (x - w / 2, y)],
                      fill=DECISAO, outline=(122, 92, 30), width=2)
        elif forma == "documento":
            d.rectangle([x - w / 2, y - 16, x + w / 2, y + 12], fill=(253, 250, 240),
                        outline=VERDE, width=2)
            d.arc([x - w / 2, y + 2, x, y + 24], 0, 180, fill=VERDE, width=2)
            d.arc([x, y - 6, x + w / 2, y + 16], 0, 180, fill=VERDE, width=2)
        else:
            d.rectangle([x - w / 2, y - 16, x + w / 2, y + 16],
                        fill=(253, 250, 240), outline=VERDE, width=2)
        texto_centro(d, x, y, rotulo, MONO(12))

    # carimbo da prancha (canto do papel) e o CONFERIDO final
    d.rectangle([598, 384, 764, 410], outline=VERDE, width=1)
    d.text((608, 388), "PRANCHA 01 · ESC 1:1", font=MONO(9), fill=VERDE)
    d.text((608, 399), "DESENHADO LOCALMENTE", font=MONO(9), fill=VERDE)
    if passo >= len(FORMAS) + 1:
        selo = Image.new("RGBA", (190, 52), (0, 0, 0, 0))
        sd = ImageDraw.Draw(selo)
        sd.rectangle([2, 2, 188, 50], outline=VERDE + (230,), width=3)
        sd.rectangle([7, 7, 183, 45], outline=VERDE + (230,), width=1)
        texto_centro(sd, 95, 26, "CONFERIDO", MONO_B(19), VERDE + (235,))
        selo = selo.rotate(7, expand=True, resample=Image.BICUBIC)
        img.paste(selo, (118, 358), selo)
    return img


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    final = cena(len(FORMAS) + 1)
    final.save(assets / "print.png")
    quadros = [cena(p) for p in range(len(FORMAS) + 2)] + [final, final]
    quadros[0].save(
        assets / "demo.gif",
        save_all=True,
        append_images=quadros[1:],
        duration=[420] + [520] * len(FORMAS) + [520, 900, 900],
        loop=0,
    )
    print(f"print.png e demo.gif gerados em {assets} ({LARG}x{ALT}, {len(quadros)} quadros)")


if __name__ == "__main__":
    main()
