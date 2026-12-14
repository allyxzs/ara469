#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) desenhando a maquete
com os valores reais da demo do ARA 469 (lidos da saída do binário)."""
import math
import pathlib
import re
import subprocess

from PIL import Image, ImageDraw, ImageFont

RAIZ = pathlib.Path(__file__).resolve().parent.parent
W, H = 820, 460

PAPEL = (232, 220, 195)
PAPEL_CLARO = (244, 236, 216)
MADEIRA = (138, 109, 59)
PAPELAO = (201, 177, 140)
BORDA = (138, 117, 80)
TINTA = (59, 47, 35)
CINZA = (107, 91, 69)
VERMELHO = (192, 57, 43)
LARANJA = (230, 126, 34)
AMARELO = (212, 172, 13)
VERDE = (125, 140, 92)
CEU = (207, 224, 232)
CHAO = (217, 201, 163)


def fonte(tamanho, negrito=False):
    candidatos = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for c in candidatos:
        if pathlib.Path(c).exists():
            return ImageFont.truetype(c, tamanho)
    return ImageFont.load_default()


def fonte_mono(tamanho):
    c = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
    if pathlib.Path(c).exists():
        return ImageFont.truetype(c, tamanho)
    return ImageFont.load_default()


def valores_demo():
    saida = subprocess.run(
        [str(RAIZ / "bin" / "ara469"), "demo"],
        capture_output=True, text=True, check=True,
    ).stdout
    m = re.search(r"Resumo: (\d+) achado\(s\) — (\d+) alto\(s\), (\d+) médio\(s\), (\d+) baixo\(s\)", saida)
    nota = re.search(r"Nota do alicerce: (\d+)/100 — (.+)\.", saida)
    return {
        "total": int(m.group(1)), "alto": int(m.group(2)),
        "medio": int(m.group(3)), "baixo": int(m.group(4)),
        "nota": int(nota.group(1)), "veredito": nota.group(2),
    }


# (nome, achados, cor do telhado) — conferidos na demo/testes
PREDIOS = [
    ("web", 2, VERMELHO),
    ("assets", 3, VERMELHO),
    ("principal", 4, VERMELHO),
    ("app", 1, LARANJA),
]

ACHADOS = [
    ("ALTO", "SG web aberto 0.0.0.0/0", VERMELHO),
    ("ALTO", "bucket assets public-read", VERMELHO),
    ("ALTO", "RDS público, sem cripto", VERMELHO),
    ("ALTO", "senha sem sensitive", VERMELHO),
    ("MÉDIO", "provider sem pin/backend", LARANJA),
    ("MÉDIO", "count frágil; módulo solto", LARANJA),
]


def cena(v, quadro=5, total_quadros=6):
    img = Image.new("RGB", (W, H), PAPEL)
    d = ImageDraw.Draw(img)
    # prancheta
    d.rectangle([10, 10, W - 10, H - 10], outline=MADEIRA, width=8)
    # placa da obra
    d.rectangle([30, 28, 560, 104], fill=PAPEL_CLARO, outline=BORDA, width=2)
    d.text((46, 38), "ARA 469 · Alicerce", font=fonte(27, True), fill=TINTA)
    d.text((46, 72), "A base, conferida antes da obra", font=fonte(16), fill=CINZA)
    # alvará
    d.rectangle([586, 28, 790, 104], fill=(255, 248, 230), outline=MADEIRA, width=2)
    d.text((600, 36), "ALVARÁ DE OBRA", font=fonte_mono(12), fill=CINZA)
    d.text((600, 54), f"{v['nota']}/100", font=fonte(26, True), fill=VERMELHO)
    d.text((600, 84), "não concretar", font=fonte_mono(11), fill=TINTA)
    # maquete: céu e chão
    d.rectangle([30, 120, 560, 392], fill=CEU, outline=BORDA, width=2)
    d.rectangle([30, 330, 560, 392], fill=CHAO)
    base = 356
    d.rectangle([30, base, 560, base + 5], fill=BORDA)
    # prédios de papelão
    for i, (nome, achados, cor) in enumerate(PREDIOS):
        x = 58 + i * 122
        h = 74 + achados * 34
        y = base - h
        d.rectangle([x, y, x + 88, base], fill=PAPELAO, outline=BORDA, width=2)
        d.rectangle([x, y, x + 88, y + 10], fill=cor)
        wy = y + 20
        while wy + 15 < base - 6:
            for wx in (x + 12, x + 38, x + 64):
                d.rectangle([wx, wy, wx + 13, wy + 15], fill=PAPEL_CLARO, outline=BORDA)
            wy += 27
        d.text((x + 4, base + 10), nome, font=fonte_mono(13), fill=TINTA)
        d.text((x + 4, base + 26), f"{achados} achado(s)", font=fonte_mono(11), fill=CINZA)
        if cor == VERMELHO:  # cone
            cx = x + 98
            d.polygon([(cx, base), (cx + 20, base), (cx + 10, base - 26)], fill=LARANJA)
            d.rectangle([cx + 4, base - 14, cx + 16, base - 9], fill=(255, 255, 255))
    # grua girando conforme o quadro
    ang = math.radians(-14 + quadro * (28 / max(total_quadros - 1, 1)))
    gx, gy = 512, base
    topo = (gx + math.sin(ang) * 190, gy - math.cos(ang) * 190)
    d.line([gx, gy, topo[0], topo[1]], fill=MADEIRA, width=5)
    d.line([topo[0] - 150, topo[1], topo[0] + 44, topo[1]], fill=MADEIRA, width=4)
    cabo_x = topo[0] - 110
    d.line([cabo_x, topo[1], cabo_x, topo[1] + 58], fill=(110, 86, 38), width=2)
    d.rectangle([cabo_x - 15, topo[1] + 58, cabo_x + 15, topo[1] + 76],
                fill=(169, 138, 86), outline=(110, 86, 38))
    # ficha lateral com achados aparecendo por quadro
    d.rectangle([578, 120, 790, 392], fill=(251, 246, 233), outline=BORDA, width=2)
    d.text((592, 130), "Ficha da obra", font=fonte(17, True), fill=TINTA)
    d.text((592, 154), f"{v['total']} achados · {v['alto']} altos", font=fonte_mono(12), fill=CINZA)
    mostrar = ACHADOS[: max(1, round(len(ACHADOS) * (quadro + 1) / total_quadros))]
    y = 182
    for nivel, texto, cor in mostrar:
        d.rectangle([592, y, 598, y + 32], fill=cor)
        d.text((606, y), nivel, font=fonte_mono(11), fill=cor)
        # quebra simples em duas linhas
        palavras, linhas, atual = texto.split(), [], ""
        for p in palavras:
            if len(atual) + len(p) > 24:
                linhas.append(atual)
                atual = p
            else:
                atual = f"{atual} {p}".strip()
        linhas.append(atual)
        for j, linha in enumerate(linhas[:2]):
            d.text((606, y + 14 + j * 13), linha, font=fonte(12), fill=TINTA)
        y += 36
    # fita zebrada
    for i in range(20):
        x = 30 + i * 38
        cor = (241, 196, 15) if i % 2 == 0 else (43, 43, 43)
        d.polygon([(x, 408), (x + 19, 408), (x + 9, 424), (x - 10, 424)], fill=cor)
    d.text((30, 430), "127.0.0.1:4690 · só lê texto · nunca roda terraform",
           font=fonte_mono(13), fill=CINZA)
    return img


def main():
    v = valores_demo()
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    cena(v, quadro=5).save(assets / "print.png")
    quadros = [cena(v, quadro=i) for i in range(6)]
    quadros[0].save(
        assets / "demo.gif", save_all=True, append_images=quadros[1:],
        duration=900, loop=0,
    )
    print(f"print.png e demo.gif gerados (nota {v['nota']}, {v['total']} achados)")


if __name__ == "__main__":
    main()
