# Suporte de placa de vídeo Pichau SPV-50 (PG-SPV-BK01): chapa de aço dobrada, 145 mm de altura, medido nas fotos da própria Pichau.
from base import *

TINTA = mat("tinta do suporte", 0.026, 0.62)
BORR = mat("borracha do suporte", 0.010, 0.85)
SX, SY, SZ = 75.0, -75.5, 87.0  # meio da coluna, face da frente dela e o chão em que apoia


def parafuso(p, mx):
    """O de apertar com a mão, recartilhado, com a fenda em cruz. A cabeça sai em +z."""
    p.torno([(3.4, 0), (3.4, 1.0), (4.3, 1.2), (4.6, 1.8), (4.6, 8.2), (4.0, 9.0), (3.2, 9.0), (2.9, 7.6), (0, 7.6)], PLAST2, mx=mx, lados=36)
    for i in range(20):
        p.caixa((0, 0, 0), (0.55, 0.7, 5.8), PLAST2, 0.1, giro=mx @ rot(18 * i, "Z") @ mover(4.65, 0, 5.0))
    for g in (0, 90):
        p.caixa((0, 0, 0), (3.6, 0.9, 0.5), TINTA, 0, giro=mx @ rot(g, "Z") @ mover(z=7.7))


def suporte(topo, fundo):
    """`topo` e `fundo` são as faces da placa de vídeo que os dois braços apertam."""
    p = Peca("suporte", grade=16)
    N = na_porta(SX, SY, SZ)
    A, L, F = 145.0, 10.5, 5.9  # altura, meia largura e a aba
    fenda = arredonda([(-2.6, 17), (2.6, 17), (2.6, 139), (-2.6, 139)], 2.5, 5)
    p.chapa([(-L, 1), (L, 1), (L, A), (-L, A)], [fenda], 1.2, TINTA, mx=N @ mover(z=-1.2))
    for s in (-1, 1):
        # A aba da coluna, que embaixo se abre num reforço em diagonal, e a sapata que sai dela para o lado.
        lado = [(0, 1), (0, A), (F - 1.2, A), (F, A - 1.2), (F, 37.7), (35.6, 8.6), (37.6, 5.4), (38, 1)]
        G = quadro((SX + s * L, SY, SZ), (0, 1, 0), (s, 0, 0))  # x local para dentro do gabinete
        p.chapa([(x, z * s) for x, z in lado], [], 1.2, TINTA, mx=G @ mover(z=-1.2))
        sapata = arredonda([(s * L, -4.3), (s * (L + 40), -4.3), (s * (L + 40), 42), (s * L, 42)], 3.2, 4)
        p.chapa(sapata, [], 1.1, TINTA, mx=mover(SX, SY, SZ))
    # O que corre por dentro da coluna: uma chapa para cada braço, as duas presas pelo mesmo parafuso.
    dentro = SY + 1.3
    for z0, z1, y in ((topo - 62, topo + 7.5, dentro + 1.1), (fundo - 34, fundo - 3.2, dentro)):
        p.chapa([(-8, z0), (8, z0), (8, z1), (-8, z1)], [arredonda([(-2.4, z0 + 6), (2.4, z0 + 6), (2.4, z1 - 12), (-2.4, z1 - 12)], 2.3, 4)], 1.1, TINTA, mx=na_porta(SX, y + 1.1, 0))
    for z, cima in ((topo + 2.2, True), (fundo - 2.2 - 5.4, False)):
        # Braço em calha, com a almofada de borracha do lado da placa.
        x, y0, y1, h = SX, dentro, SY + 36, 5.4
        chao = z + h - 1.2 if cima else z
        p.chapa(arredonda([(x - 9.4, y0), (x + 9.4, y0), (x + 9.4, y1), (x - 9.4, y1)], 1.6, 3), [], 1.2, TINTA, mx=mover(z=chao))
        for s in (-1, 1):
            p.caixa((x + s * 8.8, (y0 + y1) / 2, z + h / 2), (1.2, y1 - y0, h), TINTA, 0.3)
        p.caixa((x, y1 - 0.6, z + h / 2), (18.8, 1.2, h), TINTA, 0.3)
        p.caixa((x, (y0 + y1) / 2 + 2, z - 1.0 if cima else z + h + 1.0), (16, y1 - y0 - 6, 2.2), BORR, 0.5)
        if cima:
            parafuso(p, mover(x, SY + 22, z + h))
    parafuso(p, N @ mover(0, fundo - 14 - SZ, 0))
    # A etiqueta com o código, na sapata da esquerda.
    E = quadro((SX - L - 6.5, SY + 14, SZ + 1.15), (0, 1, 0), (0, 0, 1))
    p.chapa(arredonda([(-15.5, -3.6), (15.5, -3.6), (15.5, 3.6), (-15.5, 3.6)], 1.6, 4), [], 0.1, mat("papel", 0.48, 0.6), mx=E, so_topo=True)
    r = random.Random(50)
    x = -12.5
    while x < 12.5:
        w = r.choice((0.25, 0.4, 0.6))
        p.caixa((0, 0, 0), (w, 3.0, 0.06), PLAST2, 0, giro=E @ mover(x, 1.1, 0.14))
        x += w + r.choice((0.3, 0.45))
    p.texto("SPVBK01", 1.9, PLAST2, E @ mover(0, -2.0, 0.12), fonte="segoeui.ttf")
    return p
