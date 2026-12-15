#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): a biblioteca antiga
do ARA 596 desenhada com PIL a partir da saída real da demo — estantes
de madeira com lombadas, poltrona de couro e caderno de anotações."""
import json
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
PAREDE = (42, 28, 18)
MADEIRA = (76, 47, 24)
MADEIRA_ESC = (42, 24, 10)
OURO = (201, 162, 77)
CREME = (232, 213, 174)
PAPEL = (255, 248, 230)
TINTA = (46, 32, 19)
COURO = (107, 53, 32)
COURO_CLARO = (138, 70, 48)
LOMBADAS = [(93, 47, 40), (39, 68, 53), (46, 58, 92), (107, 74, 31),
            (74, 44, 79), (112, 66, 20)]


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
                    if negrito else
                    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def estante(d, leituras, progresso):
    """Estante de madeira com duas prateleiras de lombadas."""
    d.rectangle([36, 84, 300, 330], fill=MADEIRA, outline=MADEIRA_ESC, width=6)
    for prateleira in range(2):
        base = 196 + prateleira * 124
        x = 52
        for i in range(6):
            idx = prateleira * 6 + i
            largura = 30 + (idx * 13) % 12
            altura = 92 + (idx * 29) % 26
            cor = LOMBADAS[idx % len(LOMBADAS)]
            d.rounded_rectangle([x, base - altura, x + largura, base], 3,
                                fill=cor, outline=(20, 12, 6), width=2)
            for faixa in (14, altura - 18):
                d.line([x + 4, base - altura + faixa, x + largura - 4,
                        base - altura + faixa], fill=OURO, width=3)
            # marcador de página descendo na lombada do livro em leitura
            if idx == 0:
                y = base - altura + 10 + (altura - 30) * progresso
                d.polygon([(x + largura - 12, base - altura),
                           (x + largura - 3, base - altura),
                           (x + largura - 3, y), (x + largura - 7.5, y - 7),
                           (x + largura - 12, y)], fill=(179, 64, 46))
            x += largura + 5
        d.rectangle([42, base, 294, base + 12], fill=MADEIRA_ESC)


def poltrona(d):
    """Poltrona de couro com capitonê sob a luminária verde."""
    # luminária
    d.pieslice([330, 236, 402, 300], 180, 360, fill=(47, 93, 70),
               outline=(18, 38, 27), width=3)
    d.rectangle([363, 268, 369, 392], fill=(138, 106, 52))
    d.rounded_rectangle([340, 392, 392, 402], 5, fill=(110, 82, 38))
    # encosto com botões
    d.rounded_rectangle([196, 300, 330, 404], 42, fill=COURO,
                        outline=(60, 26, 12), width=5)
    for by in (326, 350, 374):
        for bx in (228, 263, 298):
            d.ellipse([bx - 5, by - 5, bx + 5, by + 5], fill=(44, 18, 6))
    # braços e assento
    d.rounded_rectangle([182, 344, 222, 416], 18, fill=COURO_CLARO,
                        outline=(60, 26, 12), width=5)
    d.rounded_rectangle([304, 344, 344, 416], 18, fill=COURO_CLARO,
                        outline=(60, 26, 12), width=5)
    d.rounded_rectangle([214, 388, 312, 418], 12, fill=COURO_CLARO,
                        outline=(60, 26, 12), width=4)
    for px in (222, 292):
        d.rectangle([px, 418, px + 12, 436], fill=MADEIRA_ESC)
    # caderno aberto no assento
    d.polygon([(238, 392), (263, 386), (263, 402), (238, 408)], fill=PAPEL,
              outline=(179, 155, 98))
    d.polygon([(263, 386), (288, 392), (288, 408), (263, 402)], fill=PAPEL,
              outline=(179, 155, 98))


def caderno(d, demo, progresso, carimbo):
    """Caderno de anotações aberto com os dados reais da demo."""
    d.rounded_rectangle([428, 84, W - 36, 402], 10, fill=PAPEL,
                        outline=(110, 82, 38), width=3)
    d.rectangle([428, 84, W - 36, 112], fill=(84, 38, 19))
    d.text(((428 + W - 36) // 2, 98), "CADERNO DE ANOTAÇÕES",
           font=fonte(14, True), fill=CREME, anchor="mm")
    for y in range(140, 402, 26):
        d.line([446, y, W - 54, y], fill=(227, 211, 168), width=2)
    d.line([472, 116, 472, 402], fill=(217, 160, 138), width=2)
    d.text((486, 128), f"progresso: {demo['paginas_lidas']}/"
           f"{demo['paginas_total']} pág. "
           f"({str(demo['pct_geral']).replace('.', ',')}%)",
           font=fonte(15, True), fill=TINTA, anchor="lm")
    y = 160
    for i, livro in enumerate(demo["leituras"]):
        titulo = livro["titulo"]
        if len(titulo) > 26:
            titulo = titulo[:25] + "…"
        d.text((486, y), titulo, font=fonte(13), fill=TINTA, anchor="lm")
        d.rounded_rectangle([486, y + 10, 706, y + 24], 6,
                            fill=(233, 217, 174), outline=(179, 155, 98))
        largura = 220 * livro["pct"] / 100 * progresso
        if largura > 4:
            d.rounded_rectangle([486, y + 10, 486 + largura, y + 24], 6,
                                fill=LOMBADAS[i % len(LOMBADAS)])
        d.text((714, y + 17), f"{str(livro['pct']).replace('.', ',')}%",
               font=fonte(13, True), fill=TINTA, anchor="lm")
        y += 44
    proximo = demo["debates_proximos"][0]
    d.text((486, y + 2), f"próximo debate: {proximo['data']} "
           f"(em {proximo['dias_ate']} dias)", font=fonte(13),
           fill=TINTA, anchor="lm")
    if carimbo:
        farol = demo["leituras"][0]
        d.rectangle([520, 358, 756, 392], outline=(93, 47, 40), width=4)
        d.text((638, 375), f"TÉRMINO PREVISTO: {farol['previsao_termino']}",
               font=fonte(15, True), fill=(93, 47, 40), anchor="mm")


def cena(demo, progresso=1.0, carimbo=False):
    im = Image.new("RGB", (W, H), PAREDE)
    d = ImageDraw.Draw(im, "RGBA")
    # placa de latão
    d.rounded_rectangle([196, 14, 624, 66], 8, fill=(110, 82, 38),
                        outline=(74, 54, 20), width=3)
    d.text((W // 2, 32), "ARA 596 · FILOSOFIA & REFLEXÃO",
           font=fonte(21, True), fill=(247, 234, 208), anchor="mm")
    d.text((W // 2, 54), "leituras, debates e diário de ideias",
           font=fonte(13), fill=(236, 217, 172), anchor="mm")
    estante(d, demo["leituras"], progresso)
    poltrona(d)
    caderno(d, demo, progresso, carimbo)
    d.text((W // 2, 444), "biblioteca antiga 100% local · 127.0.0.1:5960",
           font=fonte(13), fill=(201, 171, 124), anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin/ara596"), "demo"],
                           capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    cena(demo, 1.0, carimbo=True).save(os.path.join(raiz, "assets/print.png"))
    quadros = ([cena(demo, p / 6) for p in range(0, 7)]
               + [cena(demo, 1.0)] * 2
               + [cena(demo, 1.0, carimbo=True)] * 3)
    quadros[0].save(os.path.join(raiz, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()
