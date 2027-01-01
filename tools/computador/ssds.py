# Os dois SSDs, medidos em fotos de frente, de costas, rasantes e desmontados (.local/referencias/ssd). Medidas a partir do meio da
# placa: x vai do parafuso (-40) ao conector (+40), y para cima e z para fora da placa-mãe, com o fundo da placa do SSD em 0.
# Logos e etiquetas vêm das fotos, em ssd.json. O número de série e o lote são de cada peça, então ficam de fora.
from placa_mae import *

SSD = json.loads((AQUI / "ssd.json").read_text(encoding="utf-8"))
APOIO = 3.05  # da placa-mãe até a placa do SSD: a altura dos parafusos de apoio
PCB_SSD = mat("placa do ssd", (0.0075, 0.0078, 0.0095), 0.38)
FIBRA = mat("borda da placa do ssd", (0.026, 0.026, 0.020), 0.55)
OURO_SSD = mat("contato do ssd", (0.80, 0.50, 0.15), 0.30, 0.55)
CHIP_SSD = mat("chip do ssd", (0.017, 0.0165, 0.016), 0.52, padrao=JATEADO)
CERAMICO = mat("capacitor bege", (0.33, 0.235, 0.135), 0.45)
SOLDA = mat("solda clara", 0.52, 0.30, 0.9)
PAPEL = mat("etiqueta branca", 0.47, 0.62)
TINTA = mat("tinta preta", 0.010, 0.60)
BRANCO_SSD = mat("tinta do ssd", 0.46, 0.55)
PAD = mat("manta termica", (0.30, 0.31, 0.32), 0.8)


def desenho(p, nome, m, mx, z=0.0):
    """Um logotipo ou texto do ssd.json, já em milímetros."""
    for f in SSD[nome]:
        p.chapa(f[0], f[1:], 0, m, mx=mx @ mover(z=z), so_topo=True)


def placa_m2(p, N):
    """A placa M.2 de 80 x 22 mm: a meia-lua do parafuso, o rasgo da chave M e os contatos dos dois lados."""
    lua = [(-40 + 1.75 * cos(rad(a)), 1.75 * sin(rad(a))) for a in range(-90, 91, 15)]
    rasgo = [(40, -5.47), (36.95, -5.47)] + [(36.95 + 0.6 * cos(rad(a)), -6.07 + 0.6 * sin(rad(a))) for a in (120, 150, 180, 210, 240)] + [(36.95, -6.67), (40, -6.67)]
    ponta = [(40, 9.6), (39.7, 9.9), (36.1, 9.9), (35.8, 10.2), (35.8, 11)]
    fora = lua + [(-40, 11)] + ponta[::-1] + rasgo + [(40, -9.6), (39.7, -9.9), (36.1, -9.9), (35.8, -10.2), (35.8, -11), (-40, -11)]
    p.chapa(fora, [], 0.8, PCB_SSD, mx=N, lado=FIBRA)
    for s in (0, 1):
        F = N @ mover(z=0.82) if s else N @ mover(z=-0.02) @ Matrix.Scale(-1, 4, (0, 0, 1))
        anel = [(-40 + r * cos(rad(a)), r * sin(rad(a))) for r, volta in ((2.65, range(-90, 91, 15)), (1.75, range(90, -91, -15))) for a in volta]
        p.chapa(anel, [], 0.02, OURO_SSD, mx=F, so_topo=True)
        # Contatos de meio em meio milímetro, desencontrados entre um lado e o outro.
        for i in range(37 + s):
            y = 9.25 - 0.5 * i - (0.25 if s else 0)
            if y > -5.2 or y < -6.95:
                p.chapa(ret(37.65, y - 0.175, 39.85, y + 0.175), [], 0.02, OURO_SSD, mx=F, so_topo=True)


def pecinha(p, F, x, y, lx, ly, alto, m, pontas=SOLDA):
    """Um componente soldado: o corpo e, nas duas pontas, o metal."""
    deitado = lx >= ly
    k = 0.24 * max(lx, ly)
    p.caixa((0, 0, 0), (lx - 2 * k, ly, alto) if deitado else (lx, ly - 2 * k, alto), m, 0.05, giro=F @ mover(x, y, alto / 2))
    for s in (-1, 1):
        c = (x + s * (lx - k) / 2, y) if deitado else (x, y + s * (ly - k) / 2)
        p.caixa((0, 0, 0), (k, ly * 1.02, alto * 1.04) if deitado else (lx * 1.02, k, alto * 1.04), pontas, 0.08, giro=F @ mover(*c, alto * 0.52))


def quadradinhos(p, mx, q, lado, semente, m, qr=False):
    """O código quadrado da etiqueta: a borda é a de verdade; o miolo é só desenho."""
    dado = random.Random(semente)

    def cheio(i, j):
        if not qr:
            return i == 0 or j == 0 or (j == q - 1 and i % 2 == 0) or (i == q - 1 and j % 2 == 1) or (0 < i < q - 1 and 0 < j < q - 1 and dado.random() < 0.5)
        for a, b in ((0, 0), (0, q - 7), (q - 7, q - 7)):
            u, v = i - a, j - b
            if -1 <= u <= 7 and -1 <= v <= 7:
                return 0 <= u <= 6 and 0 <= v <= 6 and (u in (0, 6) or v in (0, 6) or (2 <= u <= 4 and 2 <= v <= 4))
        return dado.random() < 0.48

    for j in range(q):
        linha = [cheio(i, j) for i in range(q)] + [False]
        i = 0
        while i < q:
            f = i
            while linha[f]:
                f += 1
            if f > i:
                p.chapa(ret(i * lado, j * lado, f * lado, (j + 1) * lado), [], 0, m, mx=mx, so_topo=True)
            i = f + 1


def barra(p, N, corte, x0, x1, m, chanfro=0.22, grao=1):
    """Um pedaço comprido de perfil: `corte` é a seção (y, z), no sentido anti-horário de quem olha do conector; x0 e x1 dizem onde ele começa e
    acaba em cada y, para os cortes na diagonal. A beirada de cima é quebrada também nas pontas."""
    topo = max(z for _, z in corte)
    vs, n = [], len(corte)
    for ponta, lado in ((x0, 1), (x1, -1)):
        for y, z in corte:
            vs.append((ponta(y) + (lado * chanfro if z > topo - 1e-6 else 0), y, z))
    fs = [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)] + [tuple(range(n))[::-1], tuple(range(n, 2 * n))]
    p.malha(vs, fs, m, mx=N, uv=lambda x, y, z: (x, y - grao * z))


def ssd_kingston():
    """Kingston FURY Renegade de 2 TB com dissipador, 80 x 23,7 x 10,5 mm: a calha de baixo sobe dos dois lados e abraça o bloco de cima, que
    tem três painéis no meio e três de cada lado, separados por dois canais compridos e dois cortes na diagonal."""
    p = Peca("ssd kingston")
    N = no(290, 640, APOIO) @ mover(39.5)
    casca = mat("dissipador do kingston", (0.0165, 0.0165, 0.017), 0.46, 0.35, padrao=JATEADO)
    fundo = mat("canal do kingston", 0.0085, 0.50, 0.3)
    placa_m2(p, N)
    # O que se vê da placa nas duas pontas: os chips no escuro, a manta e as pecinhas perto do conector.
    p.caixa((0, 0, 0), (72, 20.4, 1.7), CHIP_SSD, 0.1, giro=N @ mover(-1.6, 0, 1.65))
    p.caixa((0, 0, 0), (72, 20.4, 1.5), CHIP_SSD, 0.1, giro=N @ mover(-1.6, 0, -0.75))
    F = N @ mover(z=0.8)
    for y in (8.4, 5.4, 1.9, -1.1, -3.1, -4.6):
        for d in (-0.32, 0.32):
            pecinha(p, F, 37.05, y + d, 0.62, 0.34, 0.3, RESISTOR)
    for y in (8.0, 7.0, 6.0, 5.0, -3.6, -4.6, -5.6, -7.6):
        pecinha(p, F, -39.25, y, 0.34, 0.66, 0.3, CERAMICO)
    # A calha: o fundo, com os cantos recortados do lado do parafuso, e as duas paredes, que passam um pouco dele e viram um ganchinho.
    B = N @ mover(z=-2.6)
    p.chapa([(34.75, 11.1), (34.0, 11.84), (-40.3, 11.84), (-40.3, 9.6), (-39.4, 9.2), (-39.4, 6.5), (-36.8, 6.2), (-36.8, -6.2), (-39.4, -6.5), (-39.4, -9.2), (-40.3, -9.6), (-40.3, -11.84), (34.0, -11.84), (34.75, -11.1)], [], 0.9, casca, mx=B, uv=lambda x, y, z: (x, y))
    parede = 6.55
    for s in (-1, 1):
        yy = lambda a: (a, 11.84) if s > 0 else (-11.84, -a)
        a, b = yy(11.14)
        barra(p, N, [(a, -2.5), (b, -2.5), (b, parede - 0.2), (b - 0.2, parede), (a + 0.2, parede), (a, parede - 0.2)], lambda y: -40.3, lambda y: 36.35, casca, 0.0)
        p.caixa((0, 0, 0), (0.7, 0.95, parede - 0.6), casca, 0.12, giro=N @ mover(-40.55, s * 11.55, (parede - 2.4) / 2))
    # O bloco: a base, que é o chão dos canais, e os painéis.
    chao, alto = 4.55, 7.9
    p.chapa(ret(-38.75, -11.05, 36.4, 11.05, 0.3, 2), [], chao - 2.5, fundo, mx=N @ mover(z=2.5), lado=casca)
    diagonal = lambda c: lambda y: c + 0.572 * (y - 5.38)  # os dois cortes sobem para o lado do conector
    c1, c2, meia = -13.55, 19.05, 1.2
    faixas = [lambda y: -38.75, lambda y: diagonal(c1 - meia)(y)], [diagonal(c1 + meia), diagonal(c2 - meia)], [diagonal(c2 + meia), lambda y: 36.4]
    for x0, x1 in faixas:
        barra(p, N, [(-5.5, chao), (5.4, chao), (5.4, alto - 0.22), (5.18, alto), (-5.28, alto), (-5.5, alto - 0.22)], x0, x1, casca)
        # Os de fora descem numa rampa até a parede da calha.
        for s in (-1, 1):
            corte = [(7.35, chao), (10.95, chao), (10.95, alto - 1.75), (10.5, alto - 1.25), (9.55, alto), (7.57, alto), (7.35, alto - 0.22)]
            barra(p, N, corte if s > 0 else [(-y, z) for y, z in corte[::-1]], x0, x1, casca, grao=s)
    desenho(p, "kingston frente", BRANCO_SSD, N, alto + 0.04)
    # A etiqueta, por baixo. Vista de lá, o conector fica na esquerda.
    R = N @ mover(z=-2.6) @ rot(180, "Y")
    p.chapa(ret(-34.25, -8.85, 36.3, 8.85, 0.7, 4), [], 0.06, PAPEL, mx=R)
    T = R @ mover(z=0.10)
    desenho(p, "kingston etiqueta", TINTA, T)
    p.texto("EIFK31.7", 1.42, TINTA, T @ mover(12.15, 4.75), fonte="bahnschrift.ttf", esp=0, centro=False, esticado=0.95)
    quadradinhos(p, T @ mover(0.05, -0.2), 18, 6.1 / 18, 2000, TINTA)
    p.chapa(circ(-18.45, 5.5, 2.45, 40), [], 0.02, mat("selo da kingston", (0.085, 0.080, 0.42), 0.32, 0.55, padrao=JATEADO), mx=T, so_topo=True, uv=lambda x, y, z: (x, y))
    for f in ([(-19.3, 3.9), (-18.6, 3.9), (-18.6, 7.0), (-19.3, 7.0)], [(-18.6, 5.1), (-17.3, 5.3), (-16.9, 6.1), (-17.3, 6.9), (-18.6, 7.0), (-18.6, 6.4), (-17.8, 6.3), (-17.8, 5.8), (-18.6, 5.7)]):
        p.chapa(f, [], 0, mat("desenho do selo", (0.24, 0.23, 0.62), 0.35, 0.5), mx=T @ mover(z=0.06), so_topo=True)
    return p


def suave(k):
    k = min(max(k, 0.0), 1.0)
    return k * k * (3 - 2 * k)


def ssd_xpg():
    """XPG GAMMIX S11 Pro de 1 TB, 80 x 22 x 6,1 mm: a chapa de alumínio escovado vermelho com as duas ondas e, no meio, a lâmina preta que
    abre para o conector, onde fica o logotipo."""
    p = Peca("ssd xpg")
    N = no(325, 785, APOIO) @ mover(39.5)
    vermelho = mat("vermelho xpg", (0.44, 0.0062, 0.0085), 0.32, 1.0, padrao=ESCOVA_FINA)
    preto = mat("lamina do xpg", (0.0125, 0.0125, 0.0135), 0.36, 0.7, padrao=ESCOVA_FINA)
    placa_m2(p, N)
    F = N @ mover(z=0.8)
    # Embaixo do dissipador: os chips com a manta, e o que aparece nas pontas.
    p.caixa((0, 0, 0), (68, 18, 1.2), CHIP_SSD, 0.1, giro=F @ mover(-1.5, 0, 0.6))
    p.caixa((0, 0, 0), (66, 15.5, 0.7), PAD, 0.1, giro=F @ mover(-1.5, 0, 1.5))
    for s in (-1, 1):
        for x in (-39.1, -37.7):
            for y in (9.9, 8.6):
                p.chapa(circ(x, s * y, 0.52, 16), [circ(x, s * y, 0.30, 12)], 0.02, OURO_SSD, mx=F, so_topo=True)
    for y in (8.6, 6.2, 3.8, 1.4, -1.0, -3.4, -8.2):
        pecinha(p, F, 36.85, y, 0.55, 1.1, 0.5, CERAMICO)
    xs, ys = zip(*SSD["xpg faixa"])

    def entre(x, tab):
        """O valor de uma tabela em x, com a curva passando macia pelos pontos."""
        i = max(0, min(len(tab) - 2, sum(a <= x for a, _ in tab) - 1))
        (xa, a), (xb, b) = tab[i], tab[i + 1]
        k = (x - xa) / (xb - xa)
        da = (b - tab[i - 1][1]) / (xb - tab[i - 1][0]) if i else (b - a) / (xb - xa)
        db = (tab[i + 2][1] - a) / (tab[i + 2][0] - xa) if i + 2 < len(tab) else (b - a) / (xb - xa)
        h = xb - xa
        return a * (2 * k**3 - 3 * k**2 + 1) + da * h * (k**3 - 2 * k**2 + k) + b * (3 * k**2 - 2 * k**3) + db * h * (k**3 - k**2)

    faixa = list(zip(xs, ys))
    # A crista de dentro, a parede que sobe até ela, o vale e a crista de fora, ao longo do comprimento.
    parede = [(-40, 0.65), (-30, 1.15), (-20, 1.7), (-6, 2.2), (10, 2.2), (24, 1.9), (33, 1.15), (38, 0.7)]
    crista = [(-40, 4.05), (-30, 4.35), (-15, 4.65), (0, 4.75), (15, 4.7), (28, 4.35), (38, 3.95)]
    fora_y = [(-40, 7.3), (-32, 7.9), (-20, 9.0), (-8, 9.7), (5, 9.95), (20, 10.0), (38, 9.85)]
    fora_z = [(-40, 4.30), (-25, 4.45), (-5, 4.45), (15, 4.40), (38, 4.0)]
    fundo = [(-40, 0.16), (-28, 0.36), (-12, 0.78), (5, 1.0), (20, 0.90), (32, 0.55), (38, 0.32)]
    BASE = 3.0  # onde fica a lâmina preta
    rasgos = ((-33.9, -31.3, 8.9), (-29.4, -27.1, 9.3), (-26.0, -24.4, 9.9))

    def altura(x, k):
        """O ponto da onda em x, com k de 0, na lâmina, a 1, na beirada de baixo."""
        b, d = entre(x, faixa), entre(x, parede)
        y1, z1, y2, z2 = b + d, entre(x, crista), entre(x, fora_y), entre(x, fora_z)
        vale = (z1 + z2) / 2 - entre(x, fundo)
        if k < 0.30:  # a parede, em S
            t = k / 0.30
            return b + d * t**1.15, BASE + (z1 - BASE) * sin(rad(72 * t)) / sin(rad(72))
        if k < 0.72:  # o vale
            t = (k - 0.30) / 0.42
            y = y1 + (y2 - y1) * t
            return y, vale + ((z1 - vale) * max(1 - t / 0.62, 0) ** 1.9 if t < 0.62 else 0) + ((z2 - vale) * suave((t - 0.45) / 0.55) ** 1.25 if t > 0.45 else 0)
        t = (k - 0.72) / 0.28  # a volta até a beirada
        a = rad(90 * min(t / 0.62, 1))
        y, z = y2 + (11.12 - y2) * sin(a), z2 - 1.15 * (1 - cos(a))
        return (y, z) if t <= 0.62 else (11.12, z2 - 1.15 - (z2 - 1.15 - 1.0) * (t - 0.62) / 0.38)

    comeco = [(0, -40.35), (3.6, -40.35), (4.3, -39.7), (5.5, -39.0), (8.4, -38.7), (9.6, -38.2), (10.5, -37.0), (11.2, -36.0)]
    final = [(0, 36.95), (6.5, 37.0), (7.4, 37.75), (9.6, 37.9), (10.7, 37.7), (11.2, 37.2)]
    reta = lambda v, tab: next((a + (b - a) * (v - u) / (w - u) for (u, a), (w, b) in zip(tab, tab[1:]) if u <= v <= w), tab[-1][1])
    us = sorted({round(-40 + 78 * i / 92, 3) for i in range(93)} | {round(-35.4 + 0.12 * i, 3) for i in range(100)})
    ks = [i / 9 * 0.30 for i in range(9)] + [0.30 + i / 12 * 0.42 for i in range(12)] + [0.72 + i / 12 * 0.28 for i in range(13)]
    n = len(ks)
    for s in (-1, 1):
        vs = []
        for u in us:
            for k in ks:
                y, _ = altura(u, k)
                a, b = reta(y, comeco), reta(y, final)
                # Só perto das pontas a malha se espreme: no resto, os pontos ficam em fila, e os rasgos saem lisos.
                x = a + (-35.4 - a) * (u + 40) / 4.6 if u < -35.4 else u if u < 35 else 35 + (b - 35) * (u - 35) / 3
                y, z = altura(x, k)
                # Os três rasgos estampados na beirada: caem de uma vez de um lado e sobem numa rampa do outro.
                for x0, x1, y0 in rasgos:
                    if x0 < x < x1 and y > y0 - 0.3:
                        t = (x - x0) / (x1 - x0)
                        fundo_ = 0.80 * suave((y - y0 + 0.3) / 0.9) * suave(t / 0.16) * (1 - suave((t - 0.25) / 0.75))
                        z -= fundo_ * min(1, max(z - 1.5, 0) / 1.4)
                        y -= 0.45 * fundo_ * suave((y - 10.2) / 0.8)
                vs.append((x, s * y, z))
        # O sentido da face depende do lado: a chapa é aberta por baixo.
        fs = [(i * n + j, (i + 1) * n + j, (i + 1) * n + j + 1, i * n + j + 1) for i in range(len(us) - 1) for j in range(n - 1)]
        p.malha(vs, fs if s > 0 else [f[::-1] for f in fs], vermelho, mx=N, liso=True, uv=lambda x, y, z: (x, y + (z if abs(y) > 11 else 0)))
        # A espessura da chapa nas duas pontas.
        for i, vira in ((0, s < 0), (len(us) - 1, s > 0)):
            q = vs[i * n:(i + 1) * n]
            tira = q + [(x + (0.05 if i == 0 else -0.05), y * (1 - 0.05 / 11), max(z - 0.75, 0.95)) for x, y, z in q]
            f2 = [(j, j + 1, n + j + 1, n + j) for j in range(n - 1)]
            p.malha(tira, [f[::-1] for f in f2] if vira else f2, vermelho, mx=N, uv=lambda x, y, z: (y, z))
    # A lâmina preta, com a meia-lua do parafuso.
    pts = [-38.2 + 75.1 * i / 60 for i in range(61)]
    volta = [(-40 + 3.35 * cos(rad(a)), 3.35 * sin(rad(a))) for a in range(-50, 51, 10)]
    cima = [(x, entre(x, faixa) + 0.02) for x in pts]
    lamina = volta + [(-38.9, 3.38)] + cima + [(x, -y) for x, y in cima[::-1]] + [(-38.9, -3.38)]
    p.chapa(lamina, [], 0.9, preto, mx=N @ mover(z=BASE - 0.9), uv=lambda x, y, z: (x, y))
    desenho(p, "xpg branco", BRANCO_SSD, N, BASE + 0.05)
    desenho(p, "xpg risco", mat("risco do xpg", (0.62, 0.008, 0.010), 0.42), N, BASE + 0.05)

    # As costas: a placa nua, com os componentes no lugar da foto, e a etiqueta. Visto de lá, o conector fica na esquerda.
    R = N @ rot(180, "Y")
    X = lambda x, y: ((x - 652) / 17.475, (195 - y) / 17.7)
    desenho(p, "xpg serigrafia", mat("serigrafia do ssd", 0.55, 0.55), R, 0.04)
    def chip(x0, y0, x1, y1, alto, m=CHIP_SSD, r=0.08):
        (a, d), (c, b) = X(x0, y0), X(x1, y1)
        p.caixa((0, 0, 0), (c - a, d - b, alto), m, r, giro=R @ mover((a + c) / 2, (b + d) / 2, alto / 2), uv=lambda x, y, z: (x, y))
    deitados = [(45, y) for y in (35, 54, 76, 241, 262)] + [(98, y) for y in (77, 97, 127, 147, 165, 187, 215, 241, 262)] + [(97, 355), (390, 66), (195, 159), (190, 182), (230, 182), (270, 182), (310, 182), (235, 203), (270, 203), (230, 228), (270, 228), (475, 168), (512, 168), (547, 168), (585, 168), (625, 168), (475, 352), (513, 352), (553, 352), (1318, 279), (1318, 298)]
    em_pe = [(35, 312), (56, 312), (85, 38), (85, 290), (88, 327), (408, 33), (213, 143), (258, 143), (282, 150), (467, 70), (280, 303), (297, 303), (315, 303), (335, 303), (192, 352), (212, 352), (235, 352), (30, 155)]
    for x, y in deitados:
        grande = (x, y) in ((98, 127), (98, 187), (98, 241))
        pecinha(p, R, *X(x, y), 1.55 if grande else 1.25, 0.86 if grande else 0.66, 0.62, CERAMICO)
    for x, y in em_pe:
        pecinha(p, R, *X(x, y), 0.70, 1.30, 0.62, CERAMICO)
    pecinha(p, R, *X(198, 298), 1.6, 0.95, 0.8, CERAMICO)
    for x, y, dl in ((308, 55, 0), (358, 168, 0), (383, 155, 1), (425, 142, 1), (195, 203, 1), (183, 232, 0), (247, 303, 1), (567, 150, 1), (445, 352, 1)):
        pecinha(p, R, *X(x, y), 1.2 if dl else 0.6, 0.6 if dl else 1.2, 0.35, RESISTOR)
    # As trilhas que vão dos contatos para dentro, em pares, com uma dobra.
    trilha = mat("trilha do ssd", (0.022, 0.023, 0.028), 0.36)
    for i in range(26):
        y, x1 = 8.6 - i * 0.62 - (0.9 if i > 21 else 0), -21 + (i * 7) % 9
        y2 = y - 0.9 if i < 13 else y + 0.9
        for a, b, c, d in ((-37.2, y, -30.5 + (i % 4) * 0.5, y), (-30.5 + (i % 4) * 0.5, y, -29.6 + (i % 4) * 0.5, y2), (-29.6 + (i % 4) * 0.5, y2, x1, y2)):
            u = Vector((c - a, d - b)).normalized() * 0.07
            p.chapa([(a - u.x + u.y, b - u.y - u.x), (c + u.x + u.y, d + u.y - u.x), (c + u.x - u.y, d + u.y + u.x), (a - u.x - u.y, b - u.y + u.x)], [], 0, trilha, mx=R @ mover(z=0.02), so_topo=True)
    # As redes de resistores: várias pecinhas lado a lado.
    for i in range(9):
        pecinha(p, R, *X(121 + i * 15.6, 35), 0.52, 1.5, 0.4, RESISTOR)
    for x0, y0, linhas in ((45, 98, 3), (45, 176, 3)):
        for i in range(linhas):
            for dx in (-10, 10):
                pecinha(p, R, *X(x0 + dx, y0 + i * 17), 0.9, 0.62, 0.35, RESISTOR)
    chip(324, 17, 384, 49, 0.75)
    chip(343, 21, 366, 45, 0.77, SOLDA)
    chip(121, 312, 149, 353, 0.95)
    p.texto("WUJ1", 0.62, SERIGRAFIA, R @ mover(*X(135, 332), 1.0) @ rot(-90, "Z"), esp=0)
    chip(447, 186, 700, 336, 1.1)
    gravado = mat("gravado no chip", (0.115, 0.098, 0.078), 0.6)
    M = R @ mover(*X(548, 262), 1.15) @ rot(180, "Z")
    p.texto("NANYA", 1.35, gravado, M @ mover(-1.0, 1.9), fonte="ariblk.ttf", esp=0)
    p.texto("NT5CC256M16EP-EK", 0.78, gravado, M @ mover(0, 0), fonte="lucon.ttf", esp=0)
    # Furos dourados da placa e, na ponta do parafuso, os de teste.
    perto = [X(*q) for q in deitados + em_pe]
    for a, b, c, d in SSD["xpg furos"]:
        x, y = (a + c) / 2, (b + d) / 2
        if x < -14 and all(math.hypot(x - u, y - v) > 0.75 for u, v in perto):
            p.chapa(circ(x, y, 0.22, 10), [], 0.02, OURO_SSD, mx=R, so_topo=True)
    for x in (1303, 1328):
        for y in (12, 33, 55, 77, 98, 120, 335, 358):
            u, v = X(x, y)
            p.chapa(circ(u, v, 0.50, 16), [circ(u, v, 0.29, 12)], 0.03, OURO_SSD, mx=R, so_topo=True)
    E = R @ mover(z=1.14)
    p.chapa(ret(0.3, -9.75, 35.5, 10.05, 0.6, 4), [], 0.05, PAPEL, mx=E)
    p.chapa([(0.3, 5.05), (35.5, 5.05), (35.5, 9.45), (34.9, 10.05), (0.9, 10.05), (0.3, 9.45)], [], 0, TINTA, mx=E @ mover(z=0.09), so_topo=True)
    desenho(p, "xpg etiqueta logo", PAPEL, E, 0.13)
    desenho(p, "xpg etiqueta", TINTA, E, 0.09)
    dado, x = random.Random(11), 1.35
    while x < 16.8:
        w = dado.choice((0.12, 0.12, 0.24, 0.36))
        p.chapa(ret(x, -3.85, x + w, -0.85), [], 0, TINTA, mx=E @ mover(z=0.09), so_topo=True)
        x += w + dado.choice((0.12, 0.13, 0.25, 0.36))
    quadradinhos(p, E @ mover(24.35, -3.25, 0.09), 25, 5.5 / 25, 11, TINTA, qr=True)
    return p


def parafusos_dos_ssds(p):
    """O parafuso que segura cada SSD na meia-lua dele, por cima do apoio da placa-mãe."""
    for x, y in ((290, 640), (325, 785)):
        M = no(x, y, APOIO + 0.8) @ mover(-0.5)
        p.torno([(2.7, 0), (2.75, 0.25), (2.65, 0.85), (2.2, 1.15), (0, 1.25)], ACO_CLARO, mx=M, lados=28)
        for g in (20, 110):
            p.caixa((0, 0, 0), (2.3, 0.55, 0.1), POCO, 0, giro=M @ mover(z=1.22) @ rot(g, "Z"))
