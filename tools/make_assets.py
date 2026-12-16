#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 143 (PIL, determinístico).

Cena: preto minimalista com grade sutil, pílula roxa brilhante e a
pergunta-herói enorme; no GIF, a pergunta troca entre as áreas.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
W, H = 1280, 800
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
SERIF_B = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"

FUNDO = (7, 7, 11)
TEXTO = (245, 243, 255)
SUAVE = (157, 143, 199)
ROXO = (139, 92, 246)
ROXO_CLARO = (167, 139, 250)

PERGUNTAS = [
    ("ÉTICA", "O que é", "justiça?"),
    ("METAFÍSICA", "Temos livre-", "arbítrio?"),
    ("EPISTEMOLOGIA", "O que posso", "saber?"),
    ("EXISTENCIALISMO", "A vida tem", "sentido dado?"),
]


def fonte(tamanho, negrito=False, serif=False):
    caminho = SERIF_B if serif else (SANS_B if negrito else SANS)
    return ImageFont.truetype(caminho, tamanho)


def cena(indice=0):
    img = Image.new("RGB", (W, H), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    for x in range(0, W, 44):
        d.line([x, 0, x, H], fill=(167, 139, 250, 14))
    for y in range(0, H, 44):
        d.line([0, y, W, y], fill=(167, 139, 250, 14))
    d.ellipse([820, -300, 1500, 240], fill=(139, 92, 246, 55))
    d.text((48, 36), "143", font=fonte(52, True), fill=ROXO_CLARO)
    d.text((172, 46), "Filosofia para Todos", font=fonte(28, True), fill=TEXTO)
    d.text((174, 86), "Grandes perguntas e argumentação clara",
           font=fonte(17), fill=SUAVE)
    areas = ["Ética", "Metafísica", "Epistemologia", "Existencialismo"]
    for i, area in enumerate(areas):
        x = 640 + i * 152
        ativo = i == indice
        if ativo:
            d.rounded_rectangle([x - 5, 47, x + 142, 97], radius=25,
                                fill=(139, 92, 246, 70))
        d.rounded_rectangle([x, 52, x + 137, 92], radius=20,
                            fill=ROXO if ativo else (24, 18, 40),
                            outline=(167, 139, 250))
        d.text((x + 68, 72), area, font=fonte(14, ativo),
               fill=(255, 255, 255) if ativo else (221, 214, 254), anchor="mm")
    area, linha1, linha2 = PERGUNTAS[indice]
    d.text((64, 210), area, font=fonte(17, True), fill=ROXO_CLARO)
    d.text((60, 248), linha1, font=fonte(104, serif=True), fill=TEXTO)
    d.text((60, 368), linha2, font=fonte(104, serif=True), fill=TEXTO)
    # cartão do montador
    d.rounded_rectangle([64, 540, 760, 745], radius=24, fill=(22, 16, 40),
                        outline=(90, 70, 140), width=2)
    d.text((96, 568), "PREMISSAS → CONCLUSÃO", font=fonte(14, True),
           fill=ROXO_CLARO)
    d.text((96, 600), "P1  Livros baratos espalham ideias…", font=fonte(20),
           fill=(231, 226, 251))
    d.text((96, 636), "P2  A imprensa barateou os livros…", font=fonte(20),
           fill=(231, 226, 251))
    d.text((96, 684), "∴ Portanto, a imprensa ajudou a espalhar ideias",
           font=fonte(20, True), fill=TEXTO)
    d.rounded_rectangle([800, 540, 1216, 745], radius=24, fill=(22, 16, 40),
                        outline=(90, 70, 140), width=2)
    d.text((836, 566), "ANÁLISE", font=fonte(14, True), fill=ROXO_CLARO)
    d.text((836, 596), "100", font=fonte(72, True), fill=ROXO_CLARO)
    d.text((836, 690), "nenhuma falácia detectada", font=fonte(18), fill=SUAVE)
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    cena(0).save(os.path.join(ASSETS, "print.png"))
    quadros = [cena((i // 4) % len(PERGUNTAS)).resize((820, 513))
               for i in range(16)]
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=150, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
