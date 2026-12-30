# Fonte Galax Omega GLX850 (850 W, 80 Plus Gold, modular): 140 x 150 x 86 mm, com a ventoinha para baixo e a plaqueta OMEGA virada
# para a porta. Medidas e desenho das fotos da própria Galax.
from base import *

FX, FY, FZ = -229.4, -78.0, 1.4  # o canto de trás, do lado da porta, embaixo
FL, FA, FH = 140.0, 150.0, 84.2
CASCA = mat("casca da fonte", 0.024, 0.52)
PLACA = mat("plaqueta da fonte", 0.42, 0.42)
ESCURO = mat("escuro da fonte", 0.004, 0.8)
CABO_F = mat("cabo preto", 0.013, 0.55)


def fonte():
    p = Peca("fonte", grade=14)
    x1, y1, z1 = FX + FL, FY + FA, FZ + FH
    meio = (FX + FL / 2, FY + FA / 2)
    # Casca: tampa, laterais e fundo com a boca da ventoinha.
    p.chapa(ret(FX, FY, x1, y1, 1), [], 1.0, CASCA, mx=mover(z=z1 - 1))
    p.chapa(ret(FX, FY, x1, y1, 1), [circ(*meio, 67, 64)], 1.0, CASCA, mx=mover(z=FZ))
    p.chapa(ret(FX, FZ, x1, z1, 1), [], 1.0, CASCA, mx=na_porta(0, FY + 1, 0))
    p.chapa(ret(-x1, FZ, -FX, z1, 1), [], 1.0, CASCA, mx=na_tampa(0, y1 - 1, 0))
    p.caixa((meio[0], meio[1], FZ + FH / 2 + 8), (FL - 6, FA - 6, FH - 24), ESCURO, 0)

    # Lateral da porta: a plaqueta OMEGA, com dois cantos cortados, e o nome gravado.
    N = na_porta(FX, FY, FZ)
    a, b, c, d = 11.0, 82.0, 27.0, 62.0
    p.chapa([(a, c), (b - 9, c), (b, c + 9), (b, d), (a + 6, d), (a, d - 6)], [], 0.8, PLACA, mx=N)
    p.texto("OMEGA", 11.5, PLAST2, N @ mover(46.5, 44.5, 0.85), fonte="segoeuib.ttf", esticado=1.22)
    p.texto("G\u039bL\u039bX", 8.0, CINZA, N @ mover(110, 40, 0.05), fonte="segoeui.ttf", esticado=1.15)
    for x in (6, 134):
        for z in (14, 70):
            p.cil((FX + x, FY + 0.2, FZ + z), 2.6, 0.9, PLAST2, eixo="-y", lados=14)

    # Traseira: a colmeia, a chave e a tomada.
    T = atras(FX + 1.0, 0, 0)
    X = lambda v: -y1 + v  # da borda da tampa para a porta
    liso = [(X(8), 24), (X(52), 24), (X(60), 33), (X(60), 58), (X(52), 70), (X(8), 70)]
    p.chapa([(X(0), FZ), (X(150), FZ), (X(150), z1), (X(0), z1)], [[(X(5), 7), (X(145), 7), (X(145), 80), (X(5), 80)]], 1.0, CASCA, mx=T)
    p.chapa([(X(5), 7), (X(145), 7), (X(145), 80), (X(5), 80)], [liso], 0.6, HEX, mx=T @ mover(z=0.2))
    p.chapa(liso, [], 0.9, CASCA, mx=T)
    p.chapa(ret(X(5), 7, X(145), 80), [], 0.1, ESCURO, mx=T @ mover(z=-9), so_topo=True)
    k = X(30)
    p.chapa(ret(k - 9.5, 51, k + 9.5, 67, 1.5), [], 2.2, PLAST2, mx=T @ mover(z=0.9))
    p.caixa((0, 0, 0), (13, 10, 2.4), PLAST, 0.8, giro=T @ mover(k, 59, 3.2) @ rot(7, "Y"))
    p.texto("O", 3.2, BRANCO, T @ mover(k + 3.4, 59, 4.5))
    p.caixa((0, 0, 0), (0.7, 3.2, 0.1), BRANCO, 0, giro=T @ mover(k - 3.4, 59, 4.8))
    p.chapa([(k - 14, 27), (k + 14, 27), (k + 14, 43), (k + 9.5, 47.5), (k - 9.5, 47.5), (k - 14, 43)], [[(k - 11.4, 29.4), (k + 11.4, 29.4), (k + 11.4, 41.6), (k + 8.2, 44.8), (k - 8.2, 44.8), (k - 11.4, 41.6)]], 3.0, PLAST2, mx=T @ mover(z=0.9))
    p.chapa([(k - 11.4, 29.4), (k + 11.4, 29.4), (k + 11.4, 41.6), (k + 8.2, 44.8), (k - 8.2, 44.8), (k - 11.4, 41.6)], [], 0.2, ESCURO, mx=T @ mover(z=0.9), so_topo=True)
    for i in range(3):
        p.caixa((0, 0, 0), (1.6, 5.4, 2.4), ACO_CLARO, 0.2, giro=T @ mover(k - 7 + 7 * i, 35.5 + (3.2 if i == 1 else 0), 2.2))
    for dx in (-19.5, 19.5):
        p.cil(tuple((T @ mover(k + dx, 37, 0.8)).translation), 2.3, 1.0, PLAST2, eixo="-x", lados=14)

    # Etiqueta em cima: faixa branca com o nome e o selo dourado, e o quadro preto das medidas.
    E = quadro((meio[0], meio[1], z1), (0, 1, 0), (0, 0, 1))  # lida de quem olha pela frente do gabinete
    p.chapa(ret(-62, -52, 62, 55, 1), [], 0.15, mat("etiqueta preta", 0.007, 0.7), mx=E, so_topo=True)
    p.chapa([(-62, 30), (-6, 30), (10, 25), (62, 32), (62, 55), (-62, 55)], [], 0.2, mat("papel", 0.48, 0.6), mx=E, so_topo=True)
    p.texto("G\u039bL\u039bX", 6.2, PLAST2, E @ mover(-42, 47, 0.25), fonte="segoeui.ttf", esticado=1.1)
    p.texto("OMEGA GLX850", 6.2, PLAST2, E @ mover(-25, 38, 0.25), fonte="segoeuib.ttf")
    p.chapa(ret(33, 36.5, 43, 50.5, 1.4), [], 0.25, mat("selo 80 plus", (0.72, 0.44, 0.08), 0.35, 0.6), mx=E, so_topo=True)
    p.texto("80", 5.0, PLAST2, E @ mover(38, 45, 0.3), fonte="ariblk.ttf")
    p.texto("GOLD", 1.9, PLAST2, E @ mover(38, 39, 0.3))
    for y in (22, 13, 4, -5, -14, -22):
        p.caixa((0, 0, 0), (114, 0.35, 0.1), CINZA, 0, giro=E @ mover(0, y, 0.2))
    p.texto("850W", 5.0, BRANCO, E @ mover(0, -18, 0.2))
    for i, linha in enumerate(("AC INPUT   100-240Vac   50-60Hz   10A", "+3.3V 20A   +5V 20A   +12V 70.8A   -12V 0.3A", "TOTAL COMBINED WATTAGE   849.6W")):
        p.texto(linha, 2.2, CINZA, E @ mover(0, 17.5 - i * 9, 0.2))

    # Painel modular, virado para a frente do gabinete: três fileiras de conectores, os cabos e o que se lê em cada um.
    M = na_frente(x1 - 1, meio[1], 0)
    p.chapa(ret(-75, FZ, 75, z1, 1), [], 1.0, CASCA, mx=M)
    encaixes = []
    def conector(x, z, n):
        w = n * 4.3 + 1.6
        p.chapa(ret(x, z - 5.2, x + w, z + 5.2, 0.8), [], 5.0, PLAST2, mx=M @ mover(z=1))
        p.caixa((0, 0, 0), (5, 3.4, 4.6), PLAST2, 0.3, giro=M @ mover(x + w / 2, z + 6.2, 3.3))
        for i in range(n):
            for j in (-1, 1):
                p.caixa((0, 0, 0), (2.9, 2.9, 0.2), ESCURO, 0, giro=M @ mover(x + 2.95 + i * 4.3, z + j * 2.3, 6.0))
        encaixes.append((x + w / 2, z))
        return x + w
    x = conector(-58, 62, 5)
    conector(x + 5, 62, 9)
    x = -62
    for n in (3, 3, 3, 4, 4, 4):
        x = conector(x, 40, n) + (3.4 if n == 3 else 2.4)
    x = -62
    for n in (3, 3, 6, 4, 4):
        x = conector(x, 19, n) + 3.6
    p.texto("M/B", 2.2, BRANCO, M @ mover(-25, 74, 1.02))
    p.texto("12VHPWR", 2.2, BRANCO, M @ mover(-8, 10, 1.02))
    p.texto("CPU 4+4 & PCIe 6+2", 2.2, BRANCO, M @ mover(34, 10, 1.02))
    # Quatro chicotes: saem dos conectores e sobem por trás da bandeja.
    c = Peca("cabos da fonte")
    for q, (i, n, alto) in enumerate(((1, 9, 118), (3, 4, 104), (9, 6, 96), (6, 4, 110))):
        cx, cz = encaixes[i]
        for j in range(n):
            for s in (-1, 1):
                o = (j - (n - 1) / 2) * 4.2
                p0 = M @ Vector((cx + o, cz + s * 2.2, 5.5))
                c.tubo([tuple(p0), (p0.x + 14, p0.y, p0.z), (p0.x + 34 + q * 9 + s, 40 + o * 0.6, cz * 0.7 + 14 + s * 1.4), (p0.x + 46 + q * 10 + o * 0.5, 84, 44 + s), (p0.x + 48 + q * 10 + o * 0.8, 96 + s, alto - 20)], 1.4, CABO_F, lados=5, passos=4)

    # Embaixo: a ventoinha de 140 mm com a grade de arame e o nome no miolo.
    B = quadro((*meio, FZ), (1, 0, 0), (0, 0, -1))
    p.torno([(66.8, 0), (66.8, -10)], PLAST2, mx=B, lados=64)
    p.torno([(66.8, -10), (0, -10)], ESCURO, mx=B, lados=48)
    for q in range(9):
        g = rot(40 * q, "Z")
        p.malha([(20, -4, -5.5), (64, -20, -4), (62, 10, -8), (20, 6, -8)], [(0, 1, 2, 3)], PLAST, mx=B @ g)
    p.torno([(21, -8), (21, -2.6), (0, -2.2)], PLAST, mx=B, lados=48)
    p.texto("G\u039bL\u039bX", 6.5, CINZA, B @ mover(0, 0, -2.1), fonte="segoeui.ttf")
    arame = mat("arame", 0.10, 0.32, 0.9)
    for r in (27, 35, 43, 51, 59, 66):
        p.torno([(r + 0.8, 0.9), (r, 1.7), (r - 0.8, 0.9), (r, 0.1)], arame, mx=B, lados=72, fecha=True)
    for g in (45, 135):
        p.caixa((0, 0, 0), (148, 1.6, 1.6), arame, 0.4, giro=B @ rot(g, "Z") @ mover(z=2.2))
    for sx in (-1, 1):
        for sy in (-1, 1):
            p.cil(tuple((B @ mover(sx * 52.5, sy * 52.5, 0)).translation), 4, 2.6, PLAST2, eixo="-z", lados=18)
    return p
