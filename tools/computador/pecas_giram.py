# As ventoinhas (do gabinete e do radiador), a bomba, o radiador com os tubos e os pentes de memória.
from base import *


def angulo(x, y, z=0):
    """A volta do ponto em torno do eixo, de 0 a 1, começando em cima e no sentido do relógio para quem olha de frente."""
    return (math.atan2(x, y) / TAU) % 1.0


def pas(p, m, n, r0, r1, varre, corda0, corda1, z0, inclina, esp, serra=0.0, radiais=12, larg=8, curva=1.15):
    """As pás: cada uma sai do miolo e varre para trás enquanto sobe."""
    for q in range(n):
        vs, fs = [], []
        for lado in (0, 1):
            for i in range(radiais + 1):
                k = i / radiais
                r = r0 + (r1 - r0) * k
                meio = q / n * TAU - rad(varre) * k**curva
                corda = rad(corda0 + (corda1 - corda0) * k)
                for j in range(larg + 1):
                    u = j / larg - 0.5
                    a = meio + u * corda
                    dente = serra * (0.5 + 0.5 * cos(k * 34)) if j == larg else 0
                    a += dente / r
                    z = z0 + u * inclina * (1 - 0.35 * k) + 1.6 * cos(u * PI) + (esp if lado else 0) * (0.35 + 0.65 * cos(u * PI))
                    vs.append((r * cos(a), r * sin(a), z))
        w, base = larg + 1, (radiais + 1) * (larg + 1)
        for i in range(radiais):
            for j in range(larg):
                a, b, c, d = i * w + j, i * w + j + 1, (i + 1) * w + j + 1, (i + 1) * w + j
                fs += [(a, b, c, d)[::-1], (base + a, base + b, base + c, base + d)]
        borda = [j for j in range(w)] + [i * w + larg for i in range(1, radiais + 1)] + [radiais * w + j for j in range(larg - 1, -1, -1)] + [i * w for i in range(radiais - 1, 0, -1)]
        fs += [(borda[i], borda[(i + 1) % len(borda)], base + borda[(i + 1) % len(borda)], base + borda[i]) for i in range(len(borda))]
        p.malha(vs, fs, m, liso=True, t=lambda x, y, z: angulo(x, y))


def ventoinha(nome, mx, luz):
    """A do gabinete: aro redondo com 8 arcos de luz, coxins quadriculados e um filete aceso de cada lado. Frente em +z, de 0 a 25."""
    p = Peca(nome, mx)
    corpo = PLAST
    # Corpo: um cilindro aberto, com a boca arredondada.
    p.torno([(57.0, 0.6), (57.6, 0), (60.4, 0), (61, 0.6), (61, 22), (60.2, 25), (59.4, 25.6), (53.8, 25.6), (53.0, 24.8), (53.0, 21), (54.6, 17), (55.0, 6)], corpo, lados=96, fecha=True)
    # Os 8 arcos acesos, com as pontas redondas.
    aceso = mat("luz " + luz, 0.35, 0.35, luz=luz, forca=1.0)
    for i in range(8):
        meio = i * TAU / 8 + PI / 2
        a0, a1 = meio - rad(18.6), meio + rad(18.6)
        fora, dentro, n = 58.3, 56.0, 14
        pts = [(fora * cos(a0 + (a1 - a0) * j / n), fora * sin(a0 + (a1 - a0) * j / n)) for j in range(n + 1)]
        rm, rr = (fora + dentro) / 2, (fora - dentro) / 2
        c1 = (rm * cos(a1), rm * sin(a1))
        pts += [(c1[0] + rr * cos(a1 + PI * j / 5), c1[1] + rr * sin(a1 + PI * j / 5)) for j in range(1, 5)]
        pts += [(dentro * cos(a1 + (a0 - a1) * j / n), dentro * sin(a1 + (a0 - a1) * j / n)) for j in range(n + 1)]
        c0 = (rm * cos(a0), rm * sin(a0))
        pts += [(c0[0] + rr * cos(a0 + PI + PI * j / 5), c0[1] + rr * sin(a0 + PI + PI * j / 5)) for j in range(1, 5)]
        p.chapa(pts, [], 0.5, aceso, mx=mover(z=25.5), t=lambda x, y, z: angulo(x, y))
    # O filete de luz por dentro da boca e os das laterais do corpo.
    p.torno([(53.1, 24.9), (52.6, 24.5), (52.6, 23.9), (53.1, 23.4)], aceso, lados=96, t=lambda x, y, z: angulo(x, y))
    for i in range(4):
        a = i * PI / 2
        p.torno([(60.9, 11.2), (61.5, 11.5), (61.5, 13.1), (60.9, 13.4)], aceso, a0=a - rad(27), a1=a + rad(27), lados=20, t=lambda x, y, z: angulo(x, y))
    # Coxins dos cantos: base de plástico e almofada quadriculada, com o furo do parafuso.
    for sx in (-1, 1):
        for sy in (-1, 1):
            canto = [(60 * sx, 33.5 * sy), (60 * sx, 53.5 * sy), (53.5 * sx, 60 * sy), (33.5 * sx, 60 * sy)]
            a0, a1 = math.atan2(60 * sy, 33.5 * sx), math.atan2(33.5 * sy, 60 * sx)
            volta = (a1 - a0 + PI) % TAU - PI
            fundo = [(60.6 * cos(a0 + volta * j / 8), 60.6 * sin(a0 + volta * j / 8)) for j in range(1, 8)]
            # Duas abas por canto, uma de cada lado, com o vão no meio; por fora de cada uma, a almofada quadriculada.
            for z, e, m, enc in ((0.9, 4.6, corpo, 0.5), (20.0, 4.6, corpo, 0.5), (0, 1.2, BORRACHA, 1.4), (24.2, 1.6, BORRACHA, 1.4)):
                c = (47.5 * sx, 47.5 * sy)
                forma = [(x + (c[0] - x) * enc / 14, y + (c[1] - y) * enc / 14) for x, y in canto + fundo]
                p.chapa(forma, [circ(52.5 * sx, 52.5 * sy, 2.3, 16)], e, m, mx=mover(z=z))
            for i in range(5):
                for j in range(5 - abs(i - 2) // 2):
                    x, y = 38.5 + i * 4.2, 57.0 - j * 4.2
                    if math.hypot(x, y) > 63 and x + y < 109 and math.hypot(x - 52.5, y - 52.5) > 4.6:
                        p.caixa((x * sx, y * sy, 26.2), (2.7, 2.7, 0.7), BORRACHA, 0.25, giro=rot(45, "Z"))
    # Atrás: o prato do motor e os quatro braços, que saem de lado, como um cata-vento; no de cima passa o fio, preso por dois dentes.
    p.cil((0, 0, 0), 20.5, 3.4, corpo, lados=48, chanfro=0.8)
    V = rot(180, "Y")  # visto por trás, com o x para a direita de quem olha
    for (x0, y0), (x1, y1), w in (((-12, 17.5), (-47.5, 28.6), 5.0), ((12, -17.5), (47.5, -28.6), 5.0), ((17.5, 12), (30.5, 47.5), 5.6), ((-17.5, -12), (-30, -46.5), 5.0)):
        m = ((x0 + x1) / 2, (y0 + y1) / 2)
        p.caixa((0, 0, 0), (math.hypot(x1 - x0, y1 - y0) + 5, w, 3.4), corpo, 0.7, giro=V @ mover(m[0], m[1], -1.75) @ Matrix.Rotation(math.atan2(y1 - y0, x1 - x0), 4, "Z"))
    for k in (0.38, 0.72):
        p.caixa((0, 0, 0), (7, 3.0, 5.0), corpo, 0.5, giro=V @ mover(17.5 + 13 * k - 5.4, 12 + 35.5 * k + 1.8, -3.0) @ rot(70, "Z") @ rot(90, "Z"))
    for q in range(3):
        a = [(11 + q, 8 - q, -3.6), (16 + q * 1.1, 14, -4.6), (24.4 + q * 1.2, 33, -4.8), (31 + q * 1.2, 51, -4.0), (34 + q * 1.4, 59, -1.0)]
        p.tubo([tuple(V @ Vector(v)) for v in a], 0.65, PLAST2, lados=5, passos=4)
    E = V @ mover(z=0.02)
    p.torno([(18.6, 0.06), (0, 0.06)], mat("etiqueta", 0.006, 0.35), mx=E, lados=40)
    verde = mat("verde gamemax", (0.17, 0.50, 0.045), 0.5)
    p.torno([(3.6, 0.1), (3.6, 0.14), (2.2, 0.14), (2.2, 0.1)], verde, mx=E @ mover(0, 11.4), a0=rad(60), a1=rad(390), lados=20)
    p.texto("GAMEMAX", 3.0, BRANCO, E @ mover(0, 4.6, 0.08), fonte="segoeuib.ttf", inclina=0.2)
    p.texto("GMX-Rainbow-D", 1.9, verde, E @ mover(0, 0.8, 0.08))
    p.texto("DC 12V 0.25A", 2.3, BRANCO, E @ mover(0, -3.4, 0.08))
    p.texto("CE", 2.4, BRANCO, E @ mover(-1.5, -8.0, 0.08))
    p.texto("Made in China", 1.7, BRANCO, E @ mover(0, -12.6, 0.08))
    return p


def pezinhos(nome):
    """As duas de baixo ficam em cima de pés de borracha, na cobertura da fonte."""
    p = Peca.todas[nome]
    for sx in (-1, 1):
        for sy in (-1, 1):
            p.torno([(12.0, 25.7), (12.6, 26.4), (12.6, 36.4), (11.8, 37.4), (0, 37.4)], mat("pe de borracha", 0.008, 0.38), mx=mover(50.5 * sx, 50.5 * sy), lados=32)


def rotor_ventoinha(nome, mx, luz):
    p = Peca(nome, mx)
    leite = mat("pa " + luz, 0.55, 0.45, luz=luz, forca=0.42)
    pas(p, leite, 9, 16.5, 51.6, 46, 44, 30, 12, 15.5, 1.3)
    miolo = mat("miolo " + luz, 0.40, 0.35, luz=luz, forca=0.28)
    p.torno([(18.0, 5), (18.4, 5.4), (18.4, 19), (17.2, 21.6), (14.5, 22.4), (12.2, 22.4), (11.6, 21.4), (5, 21.0), (0, 21.0)], miolo, lados=48, t=lambda x, y, z: angulo(x, y))
    return p


def ventoinha_aorus(nome, mx, luz):
    """A do radiador: moldura quadrada de cantos cortados, coxins triangulares, riscos que seguem a boca e, atrás, quatro braços curvos."""
    p = Peca(nome, mx)
    q, c = 60.0, 6.0
    fora = [(-q + c, -q), (q - c, -q), (q, -q + c), (q, q - c), (q - c, q), (-q + c, q), (-q, q - c), (-q, -q + c)]
    furos = [circ(52.5 * sx, 52.5 * sy, 2.4, 16) for sx in (-1, 1) for sy in (-1, 1)]
    sulco, relevo = mat("sulco da bomba", 0.0045, 0.40), mat("relevo da ventoinha", 0.040, 0.42)
    p.chapa(fora, [circ(0, 0, 57.6, 96)] + furos, 4.2, PLAST)
    p.chapa(fora, [circ(0, 0, 58.4, 96)] + furos, 4.2, PLAST, mx=mover(z=20.8))
    p.torno([(57.6, 0), (59.2, 2), (59.2, 23), (58.4, 25)], PLAST, lados=96, fecha=False)
    p.torno([(58.4, 25), (57.2, 23.4), (56.6, 21.0), (57.2, 13), (57.0, 0.6), (57.6, 0)], PLAST2, lados=96)
    for g in range(4):
        G = Matrix.Rotation(g * PI / 2, 4, "Z")
        # Paredes recuadas, com o encaixe que liga uma ventoinha na outra.
        p.caixa(G @ Vector((58.6, 0, 12.5)), (2.4, 84, 17) if g % 2 == 0 else (84, 2.4, 17), PLAST2, 0.4)
        p.caixa(G @ Vector((59.7, 26, 12.5)), (0.8, 13, 12) if g % 2 == 0 else (13, 0.8, 12), PLAST, 0.3)
        # O coxim: um triângulo de borracha em volta do furo, dentro de um rebaixo.
        for z, m, enc in ((25.0, sulco, 0.0), (25.35, BORRACHA, 0.7)):
            tri = [(57.4 - enc, 30.5 + enc * 2.4), (57.4 - enc, 52.6 - enc * 0.4), (52.6 - enc * 0.4, 57.4 - enc), (39.5 + enc * 2.0, 57.4 - enc)]
            p.chapa(tri, [circ(52.5, 52.5, 2.6, 16)], 0.02 if m == sulco else 0.35, m, mx=G @ mover(z=z - (0.35 if m != sulco else 0)), so_topo=m == sulco)
        # Os riscos que acompanham a boca, mais juntos perto do canto.
        for k in range(5):
            r = 60.4 + k * 1.35
            de, ate = 63 + k * 0.9, 76.5 - k * 2.4
            pts = [(r * cos(rad(a)), r * sin(rad(a))) for a in [de + (ate - de) * n / 6 for n in range(7)]]
            for a, b in zip(pts, pts[1:]):
                if max(abs(v) for v in a + b) < 59.4:
                    p.chapa([a, b, (b[0] * 1.0095, b[1] * 1.0095), (a[0] * 1.0095, a[1] * 1.0095)], [], 0, relevo, mx=G @ mover(z=25.03), so_topo=True)
    p.texto("UNLOCK", 1.5, relevo, mover(58.6, -2, 25.04) @ rot(90, "Z"), fonte="bahnschrift.ttf", esp=0)
    # Atrás: o prato do motor e os braços, que saem dele de raspão e abrem até a moldura.
    p.cil((0, 0, 0), 19.6, 3.2, PLAST, lados=56, chanfro=0.6)
    for g in range(4):
        a = rad(90 * g + 24)
        eixo = []
        for n in range(15):
            k = n / 14
            r, b = 17.5 + 40.6 * k, a + rad(66) * k**0.9
            eixo.append((r * cos(b), r * sin(b)))
        larg = 5.6 if g == 0 else 3.6
        esq, dir_ = [], []
        for n, (x, y) in enumerate(eixo):
            u, v = eixo[max(n - 1, 0)], eixo[min(n + 1, 14)]
            d = math.hypot(v[0] - u[0], v[1] - u[1])
            nx, ny = (u[1] - v[1]) / d * larg / 2, (v[0] - u[0]) / d * larg / 2
            esq.append((x + nx, y + ny)), dir_.append((x - nx, y - ny))
        p.chapa(esq + dir_[::-1], [], 3.0, PLAST, mx=mover(z=0.3))
    E = mover(z=-0.03) @ rot(180, "Y")
    p.torno([(17.6, 0), (0, 0)], mat("etiqueta", 0.006, 0.35), mx=E, lados=48)
    p.torno([(17.6, 0.03), (17.2, 0.03)], CINZA, mx=E, lados=48)
    p.marca("aguia", 7.2, BRANCO, E @ mover(0, 10.2, 0.04), esp=0)
    p.marca("aorus", 19, BRANCO, E @ mover(0, 4.2, 0.04), esp=0)
    for linha, alto, y in (("DC BRUSHLESS FAN", 1.35, -0.2), ("12V", 1.35, -2.3), ("CE   RoHS", 2.3, -5.6), ("COOLING FAN", 1.3, -9.4), ("MADE IN CHINA", 1.2, -11.8)):
        p.texto(linha, alto, BRANCO, E @ mover(0, y, 0.04), fonte="bahnschrift.ttf", esp=0)
    return p


def contorno(p, nome, larg, w, m, mx):
    """O desenho só no traço, como a águia do miolo da ventoinha."""
    l = LOGOS[nome]
    for forma in l["formas"]:
        for c in forma:
            pts = [((x - 0.5) * larg, (y - l["alto"] / 2) * larg) for x, y in c]
            pts = [a for a, b in zip(pts, pts[1:] + pts[:1]) if math.hypot(b[0] - a[0], b[1] - a[1]) > w * 0.8]
            for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
                d = math.hypot(x1 - x0, y1 - y0)
                if d > 1e-6:
                    nx, ny = (y0 - y1) / d * w / 2, (x1 - x0) / d * w / 2
                    p.chapa([(x0 - nx, y0 - ny), (x1 - nx, y1 - ny), (x1 + nx, y1 + ny), (x0 + nx, y0 + ny)], [], 0, m, mx=mx, so_topo=True)


def rotor_aorus(nome, mx, luz):
    """Nove pás em garra, com os dentes na borda de trás, e o miolo largo: o aro leitoso e a tampa preta com a águia no traço."""
    p = Peca(nome, mx)
    leite = mat("pa " + luz, 0.60, 0.42, luz=luz, forca=0.55)
    pas(p, leite, 9, 22.0, 56.0, 62, 33, 15, 13, 13.5, 2.0, serra=0.9, radiais=26, curva=1.25)
    p.torno([(21.6, 4), (23.4, 5), (23.7, 17), (23.2, 19.6), (21.6, 21.6), (19.4, 22.4), (18.0, 22.3), (17.8, 21.7)], leite, lados=72, t=lambda x, y, z: angulo(x, y))
    p.torno([(17.8, 21.6), (17.6, 22.1), (17.0, 22.2), (0, 22.2)], PLAST2, lados=72)
    fio = mat("fio do miolo", 0.30, 0.30, 0.7)
    for r in (16.7, 15.9, 15.1):
        p.torno([(r, 22.23), (r - 0.28, 22.23)], fio, lados=72)
    contorno(p, "aguia", 17.5, 0.26, fio, mover(x=0.4, z=22.23))
    return p


def enrola(p, inicio, M, raio):
    """Curva em volta do cilindro o que foi escrito reto: x vira volta, y segue o eixo e z sai da parede."""
    volta = (p.m @ M).inverted()
    for i in range(inicio, len(p.v)):
        x, y, z = volta @ p.v[i]
        a = x / raio
        p.v[i] = p.m @ M @ Vector(((raio + z) * sin(a), y, (raio + z) * cos(a) - raio))


def na_parede(a, raio, z):
    """Um quadro encostado na parede da bomba, no ângulo `a`: x acompanha a volta, y sobe com a bomba."""
    return quadro((raio * cos(a), raio * sin(a), z), (-sin(a), cos(a), 0), (cos(a), sin(a), 0))


def bomba(mx, luz):
    """AORUS WATERFORCE II: 72,8 mm de base e 65,1 mm de altura, medida nas fotos de todos os lados. Frente em +z.

    De baixo para cima: a base de cobre com oito parafusos, o aro preto com a canaleta, o corpo com as aletas cortadas na diagonal e a
    tampa que gira, com quatro rampas (uma com o lema em relevo, duas riscadas) em volta do visor espelhado.
    """
    p = Peca("bomba", mx)
    grao = mat("corpo da bomba", 0.0135, 0.62)
    fosco = mat("tampa da bomba", 0.0170, 0.50)
    sulco = mat("sulco da bomba", 0.0045, 0.40)
    relevo = mat("relevo da bomba", 0.090, 0.40)
    aco = mat("aco preto da bomba", 0.020, 0.42, 0.5)

    # A base de cobre: a borda recortada em volta dos furos, o disco de contato torneado e os parafusos de cabeça triangular.
    furos = [rad(g + d) for g in (57, 0, 180, 237, 303) for d in (-5.2, 5.2)]
    borda = []
    for i in range(480):
        a, r = TAU * i / 480, 32.6
        for b in furos:
            k = 33.4 * sin(a - b)
            if cos(a - b) > 0 and abs(k) < 2.9:
                r = min(r, 33.4 * cos(a - b) - math.sqrt(2.9**2 - k * k))
        borda.append((r * cos(a), r * sin(a)))
    voltas = [[(26 * cos(TAU * i / 480), 26 * sin(TAU * i / 480), 0.9) for i in range(480)], [(x, y, 0.9) for x, y in borda], [(x, y, 3.5) for x, y in borda]]
    p.malha([v for a in voltas for v in a], [(q * 480 + i, q * 480 + (i + 1) % 480, (q + 1) * 480 + (i + 1) % 480, (q + 1) * 480 + i) for q in range(2) for i in range(480)], COBRE)
    contato = mat("cobre torneado", (0.62, 0.285, 0.155), 0.22, 1.0)
    p.torno([(0, 0.0), (25.8, 0.0)], contato, lados=96)
    p.torno([(25.8, 0.0), (26.3, 0.4), (26.3, 0.95)], contato, lados=96)
    for r in (8, 14, 20, 24):
        p.torno([(r, -0.012), (r + 0.18, -0.012)][::-1], COBRE, lados=72)
    B = rot(180, "Y")
    for i in range(8):
        a = rad(25 + 45 * i)
        p.torno([(2.4, 0), (2.4, 0.02), (0, 0.02)], sulco, mx=mover(29.4 * cos(a), 29.4 * sin(a), 0.89) @ B, lados=20)
        p.torno([(1.9, 0), (1.7, 0.35), (0, 0.35)], ACO_CLARO, mx=mover(29.4 * cos(a), 29.4 * sin(a), 0.88) @ B, lados=20)
        p.torno([(0.85, 0.37), (0, 0.37)], sulco, mx=mover(29.4 * cos(a), 29.4 * sin(a), 0.88) @ B, lados=3)

    # O aro: a parede de fora, a canaleta escura e, no fundo dele, os furos do suporte.
    p.torno([(32.4, 3.4), (35.9, 3.4), (36.4, 3.9), (36.4, 12.6), (36.0, 13.0), (35.0, 13.0), (34.6, 12.6), (34.6, 8.4), (32.4, 8.4)], fosco, lados=120)
    p.torno([(34.5, 8.5), (32.6, 8.5)], sulco, lados=96)
    for a in furos:
        p.torno([(2.3, 0), (0, 0)], sulco, mx=mover(33.4 * cos(a), 33.4 * sin(a), 3.38) @ B, lados=18)

    # O corpo: o anel de baixo e as sete aletas de cada lado, com as pontas em diagonal e um trecho liso entre elas.
    p.torno([(33.2, 8.4), (33.2, 12.4), (34.5, 12.9), (34.8, 13.6), (34.5, 14.4), (33.9, 14.7)], fosco, lados=120)
    p.torno([(33.9, 14.7), (34.75, 15.2), (34.75, 34.2), (34.2, 34.7), (34.2, 35.3)], grao, lados=120)
    for g in (18, 198):
        for i in range(7):
            z, a0 = 15.7 + i * 2.32, rad(g + 4.4 * i)
            a1 = a0 + rad(132)
            p.torno([(34.6, z), (35.75, z + 0.25), (35.45, z + 1.72), (34.6, z + 1.9)], grao, a0=a0, a1=a1, lados=44, fecha=True)
            # As pontas trabalhadas: um corte e um pedacinho solto antes e depois de cada aleta.
            for b, larg in ((a0 - rad(2.6), 1.5), (a0 - rad(5.4), 0.8), (a1 + rad(2.6), 1.5), (a1 + rad(5.4), 0.8)):
                p.caixa((0, 0, 0), (larg, 1.5, 0.9), grao, 0.2, giro=na_parede(b, 34.95, z + 0.98) @ rot(-28, "Z"))
        for b, lado in ((rad(g - 11), 1), (rad(g + 143), 1)):
            q = [(b + rad(4.4 * k * 1.1 / 2.32), 15.4 + k * 1.1) for k in range(17)]
            vs = [(34.86 * cos(a + d), 34.86 * sin(a + d), z) for a, z in q for d in (-0.006, 0.006)]
            p.malha(vs, [(2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2) for k in range(16)], relevo)

    # A tampa: um cilindro cortado por quatro planos, que deixam o topo quase quadrado, com os cantos na parede.
    N, H, RT, D, INC = 240, 65.1, 36.0, 27.5, 0.90
    normais = [rad(g) for g in (25, 115, 205, 295)]
    raiz = math.sqrt(1 + INC * INC)
    lado = lambda a: max(cos(a - f) for f in normais)
    anel_ = lambda r, z: [(r(a) * cos(a), r(a) * sin(a), z(a)) for a in (TAU * i / N for i in range(N))]
    topo = lambda a: min(RT - 0.35, D / lado(a))
    aneis = [anel_(lambda a: RT - 0.5, lambda a: 35.3), anel_(lambda a: RT, lambda a: 35.8), anel_(lambda a: RT, lambda a: min(H - 0.35, H - max(0.0, RT * lado(a) - D) * INC)), anel_(topo, lambda a: H),
             anel_(lambda a: 26.75, lambda a: H), anel_(lambda a: 26.25, lambda a: H - 0.5), anel_(lambda a: 26.25, lambda a: H - 1.5)]
    # Em faixas separadas: a quina entre a parede, as rampas e o topo é viva.
    for q0, q1 in ((0, 2), (2, 3), (3, 4), (4, 6)):
        p.malha([v for a in aneis[q0:q1 + 1] for v in a], [(q * N + i, q * N + (i + 1) % N, (q + 1) * N + (i + 1) % N, (q + 1) * N + i) for q in range(q1 - q0) for i in range(N)], fosco, liso=q0 != 2)
    p.torno([(35.5, 35.3), (33.8, 35.3)][::-1], sulco, lados=96)
    # O lema em relevo numa rampa e os riscos nas duas do lado.
    def rampa(f, x, y, z=0.0):
        """Um ponto da rampa: x corre no sentido do relógio, y desce para a borda."""
        u, t, n = Vector((cos(f), sin(f), 0)), Vector((sin(f), -cos(f), 0)), Vector((cos(f) * INC / raiz, sin(f) * INC / raiz, 1 / raiz))
        return quadro(Vector((0, 0, H)) + u * D + t * x + (u - Vector((0, 0, INC))) * (y / raiz) + n * z, tuple(t), tuple(n))
    for k, m in ((0.05, sulco), (0.16, relevo)):
        p.texto("TEAM UP. FIGHT ON.", 2.05, m, rampa(normais[0], 0.12 if m == sulco else 0, 5.4 + (0.14 if m == sulco else 0), k), fonte="bahnschrift.ttf", esp=0, esticado=1.18)
    for f in (normais[1], normais[3]):
        for i in range(7):
            pts = []
            for k in range(17):
                x = -19 + 2.05 * k
                y = 1.1 + i * 1.32 + (x + 19) * 0.115
                if 0.4 < y < (math.sqrt(RT * RT - x * x) - D) * raiz - 0.8 and x < 13.5 - i * 1.6:
                    pts.append((x, y))
            if len(pts) > 1:
                (x0, y0), (x1, y1) = pts[0], pts[-1]
                M = rampa(f, 0, 0, 0.03)
                p.chapa([(x0, y0), (x1, y1 - 0.12), (x1 + 0.5, y1 + 0.16), (x0 + 0.3, y0 + 0.62)], [], 0, sulco, mx=M, so_topo=True)
                p.chapa([(x0 + 0.3, y0 + 0.62), (x1 + 0.5, y1 + 0.16), (x1 + 0.3, y1 + 0.30), (x0 + 0.3, y0 + 0.84)], [], 0, relevo, mx=M, so_topo=True)
    # O nome na parede da tampa, tom sobre tom, com o fio que corre até a emenda.
    for g, desenho in ((250, "aorus"), (150, "lab")):
        M, n0 = na_parede(rad(g), RT + 0.02, 40.5), len(p.v)
        if desenho == "aorus":
            p.marca("aorus", 15, relevo, M, esp=0.02)
        else:
            p.texto("AORUS DESIGNLAB", 1.15, relevo, M, fonte="bahnschrift.ttf", esp=0.02, esticado=1.2)
            for k in range(14):
                p.chapa(ret(-11 + k * 1.7, -1.75, -9.3 + k * 1.7, -1.60), [], 0.02, relevo, mx=M, so_topo=True)
        enrola(p, n0, M, RT + 0.02)

    # O visor: o aro brilhante em degraus, o espelho escuro e, por trás dele, o que acende.
    V = H - 2.3
    p.torno([(26.25, H - 1.5), (25.95, H - 1.5), (25.95, V)], BRILHO, lados=120)
    p.torno([(25.95, V), (0, V)], mat("visor da bomba", 0.010, 0.05, verniz=1.0), lados=120)
    aceso = mat("luz bomba", 0.4, 0.3, luz=luz)
    anel = lambda x, y, z: angulo(x, y)
    def arco(r0, r1, g0, g1, corte=0.0):
        """Um trecho do anel, com as duas pontas cortadas na diagonal."""
        n = max(int(abs(g1 - g0) / 3), 2)
        de, da = [rad(g0 + (g1 - g0) * i / n) for i in range(n + 1)], [rad(g0 + corte + (g1 - g0) * i / n) for i in range(n + 1)]
        vs = [(r1 * cos(a), r1 * sin(a), 0) for a in de] + [(r0 * cos(a), r0 * sin(a), 0) for a in da]
        p.malha(vs, [(i, i + 1, n + 2 + i, n + 1 + i) for i in range(n)], aceso, mx=mover(z=V + 0.10), t=anel)
    for i in range(3):
        g = 21.5 + 120 * i
        for r0, r1 in ((21.95, 22.95), (23.55, 24.8)):
            arco(r0, r1, g, g + 45, -1.2)
        arco(21.95, 24.8, g + 45.7, g + 119.3, -1.2)
    p.marca("visor", 1, aceso, mover(z=V + 0.10), esp=0, centro=False)
    p.marca("aorus", 23.2, aceso, mover(x=0.72, y=-10.35, z=V + 0.10), esp=0)
    apagado = mat("letra do visor", 0.055, 0.5)
    for letra, g in (("-", 131), ("T", 141), ("E", 149.4), ("A", 158), ("M", 167.4), ("U", 179.4), ("P", 188.2), (".", 195), ("F", 211), ("I", 219.4), ("G", 229.4), ("H", 240.6), ("T", 250.6), ("O", 265.2), ("N", 275.8), (".", 283), ("-", 293)):
        a = rad(g + 5.6)
        p.texto(letra, 1.75, apagado, quadro((19.4 * cos(a), 19.4 * sin(a), V + 0.05), (-sin(a), cos(a), 0), (0, 0, 1)), fonte="bahnschrift.ttf", esp=0)
    for i, w in enumerate((0.20, 0.10, 0.10, 0.10, 0.20)):
        # Os fios finos que riscam o espelho em paralelo à agulha.
        c, d = 7.2 + i * 2.3, Vector((cos(rad(-64.2)), sin(rad(-64.2)), 0))
        n, meio = Vector((-d.y, d.x, 0)), math.sqrt(21.4**2 - (7.2 + i * 2.3) ** 2)
        a, b = n * c - d * meio, n * c + d * meio
        p.chapa([tuple(q)[:2] for q in (a - n * w / 2, b - n * w / 2, b + n * w / 2, a + n * w / 2)], [], 0, mat("fio do visor", 0.030, 0.4), mx=mover(z=V + 0.03), so_topo=True)

    # O suporte AM4 (54 x 90 mm): os braços de aço presos no fundo do aro, o pino até a placa e a porca de quatro gomos.
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = 27.4 * sx, 45.2 * sy
            braco = [(7, 31.2), (17, 27.0), (27.5, 17.6), (34.6, 38.5), (34.2, 46.5), (30.5, 51.0), (25.0, 51.6), (20.6, 48.4)]
            p.chapa([(a * sx, b * sy) for a, b in braco], [circ(x, y, 2.6, 16)], 1.6, aco, mx=mover(z=1.7))
            p.cil((x, y, -7.3), 3.3, 9.0, ACO_CLARO, lados=20)
            p.cil((x, y, 3.3), 5.0, 1.0, PLAST2, lados=26, chanfro=0.2)
            p.torno([(5.6, 4.3), (6.1, 4.8), (6.1, 9.6), (5.6, 10.1), (2.2, 10.1), (2.0, 9.4), (0, 9.4)], ACO_CLARO, mx=mover(x, y), lados=36)
            p.torno([(2.0, 9.42), (0, 9.42)], sulco, mx=mover(x, y), lados=6)
            for g in range(4):
                p.caixa((0, 0, 0), (1.15, 3.5, 0.5), sulco, 0, giro=mover(x, y, 9.88) @ rot(45 + 90 * g, "Z") @ mover(0, 3.9))
            for g in range(24):
                p.caixa((0, 0, 0), (0.5, 0.35, 4.2), ACO_CLARO, 0, giro=mover(x, y, 7.2) @ rot(15 * g, "Z") @ mover(0, 6.12))
    return p


def radiador(mx):
    """394 x 119 x 27, deitado: comprimento em x, largura em y, z para cima. O lado dos tubos é o -x, com os bocais virados para baixo."""
    p = Peca("radiador", mx)
    L, A, H = 394.0, 119.0, 27.0
    preto = mat("pintura do radiador", 0.0160, 0.56)
    x0, x1 = -L / 2 + 24, L / 2 - 14.5
    p.caixa((-L / 2 + 12, 0, H / 2), (24, A, H), preto, 1.2)
    p.caixa((L / 2 - 7.25, 0, H / 2), (14.5, A, H), preto, 1.2)
    for s in (-1, 1):
        p.caixa(((x0 + x1) / 2, s * (A / 2 - 1.0), H / 2), (x1 - x0, 1.6, H - 0.6), preto, 0.3)
    # A moldura de cada face: estreita ao lado das aletas e mais larga, com as pontas em ângulo, onde entram os parafusos.
    furos = sorted(4 + (i - 1) * 121 + dx for i in range(3) for dx in (-52.5, 52.5))
    abas = [(x0, furos[0] + 7), (furos[1] - 7, furos[2] + 7), (furos[3] - 7, furos[4] + 7), (furos[5] - 7, x1)]
    fina, larga, ang = A / 2 - 4.4, A / 2 - 12.6, 5.0
    cima = []
    for n, (a, b) in enumerate(abas):
        cima += [(a + 1.6 if n == 0 else a, larga), (b - 1.6 if n == 3 else b, larga)] if n in (0, 3) else [(a, larga), (b, larga)]
        if n < 3:
            cima += [(b + ang, fina), (abas[n + 1][0] - ang, fina)]
    janela = cima + [(x, -y) for x, y in cima[::-1]]
    for z in (0.0, H - 1.3):
        p.chapa(ret(x0, -A / 2 + 0.2, x1, A / 2 - 0.2), [janela] + [circ(x, s * (A / 2 - 7), 1.9, 14) for x in furos for s in (-1, 1)], 1.3, preto, mx=mover(z=z))
        for x in furos:
            for s in (-1, 1):
                p.torno([(2.5, 0), (1.85, 0), (1.75, -1.2), (0, -1.2)][:3], ACO_CLARO, mx=mover(x, s * (A / 2 - 7), z + 1.32) if z > 5 else mover(x, s * (A / 2 - 7), -0.02) @ rot(180, "X"), lados=16)
    aletas = mat("aletas do radiador", 0.045, 0.42, 0.7, padrao=SERPENTINA)
    canais = 13
    passo = (A - 12) / (canais - 1)
    for i in range(canais):
        y = -A / 2 + 6 + i * passo
        p.caixa(((x0 + x1) / 2, y, H / 2), (x1 - x0, 1.9, 21), ALU, 0)
        if i < canais - 1:
            for z in (3.6, H - 3.6):
                p.chapa(ret(x0 + 1, y + 1, x1 - 1, y + passo - 1), [], 0.1, aletas, mx=mover(z=z) if z > 5 else quadro((0, 2 * y + passo, z), (1, 0, 0), (0, 0, -1)), so_topo=True)
    # Os dois bocais dos tubos e o de encher, com a tampa cega.
    for y in (-17, 31):
        p.cil((-L / 2 + 9, y, 1), 7.0, 5, preto, eixo="-z", lados=32)
        p.cil((-L / 2 + 9, y, -4), 6.6, 13, preto, eixo="-z", lados=32)
    p.torno([(7.0, 0), (7.0, 13.0), (6.6, 13.6), (5.9, 13.6), (5.7, 13.2), (0, 13.2)], preto, mx=mover(-L / 2 + 9, -34.5, 1) @ rot(180, "X"), lados=36)
    # A etiqueta branca da ponta, com os códigos.
    F = quadro((L / 2 + 0.03, -8, H / 2), (0, 1, 0), (1, 0, 0))
    papel, tinta = mat("papel", 0.48, 0.6), mat("tinta preta", 0.010, 0.6)
    p.chapa(ret(-26, -8.5, 26, 8.5, 1), [], 0, papel, mx=F, so_topo=True)
    for texto, alto, x, y in (("AORUS WATERFORCE II 360", 1.7, 4, 4.4), ("CE  FC  RoHS", 2.6, 5, -0.8), ("Made in China", 1.3, 5, -6.2)):
        p.texto(texto, alto, tinta, F @ mover(x, y, 0.02), fonte="bahnschrift.ttf", esp=0)
    sorte = random.Random(360)
    for i in range(12):
        for k in range(12):
            if sorte.random() < 0.52:
                p.chapa(ret(-24 + i * 0.75, -5.5 + k * 0.75, -23.25 + i * 0.75, -4.75 + k * 0.75), [], 0, tinta, mx=F @ mover(z=0.02), so_topo=True)
    return p


# As linhas gravadas na chapa, em mm a partir do meio do pente (x) e da borda dos contatos (y), medidas na foto oficial de frente.
LOSANGOS = [
    (-67.31, 34.10, -15.99, 20.87), (-48.75, 35.36, 2.13, 22.33), (-65.39, 27.63, 25.46, 4.56), (-63.44, 21.22, -11.57, 7.84), (-63.44, 15.05, -27.84, 6.17), (-63.44, 9.23, -46.51, 4.91),
    (-18.53, 35.36, 63.09, 5.05), (-2.86, 35.36, 63.44, 10.97), (13.87, 35.36, 63.44, 17.07), (29.54, 35.36, 63.44, 22.82), (45.57, 35.36, 65.61, 28.04), (16.30, 16.44, 46.79, 5.19), (6.72, 14.00, 27.91, 6.27),
    (-65.39, 27.63, -44.91, 35.36), (-63.44, 22.36, -28.99, 35.36), (-63.30, 16.44, -12.96, 35.36), (-63.44, 10.52, 2.72, 35.36), (-62.95, 4.77, 18.33, 35.36), (-46.51, 4.91, -16.34, 16.23), (-27.84, 6.17, -6.87, 13.93),
    (-25.05, 4.53, 65.61, 28.04), (-2.16, 22.33, 48.87, 35.36), (16.02, 20.94, 67.10, 34.38), (11.95, 7.98, 63.44, 21.36), (27.91, 6.27, 63.44, 15.40), (46.79, 5.19, 63.44, 9.41),
]


def pente(nome, mx, luz):
    """Asgard Loki W2 RGB, de pé no encaixe: y ao longo do pente, z para fora da placa-mãe, com zero na borda dos contatos.

    As medidas vêm da foto oficial de frente (133,35 mm de placa). A chaveta fica 5,6 mm para baixo do meio e a frente olha para o processador.
    """
    p = Peca(nome, mx)
    G = 3.4  # meia espessura
    chapa = mat("dissipador do pente", (0.118, 0.118, 0.126), 0.46, 0.55)
    linha = mat("linha do pente", 0.016, 0.5, 0.3)
    placa = mat("placa do pente", (0.010, 0.011, 0.014), 0.42)
    contato = mat("contato do pente", (0.62, 0.42, 0.13), 0.30, 1.0, padrao=ALETA)
    aceso = mat("luz " + luz, 0.5, 0.4, luz=luz)
    fila = lambda y: min(max(0.5 - y / 131, 0), 1)

    # A placa de circuito, com os recortes das travas nas pontas, o furo de cada canto e a chaveta.
    lado = [(66.68, 0.3), (66.68, 7.2), (64.6, 7.5), (64.6, 10.2), (66.68, 10.5), (66.68, 13.8), (64.6, 14.1), (64.6, 16.8), (66.68, 17.1), (66.68, 31.2)]
    fora = lado + [(-x, y) for x, y in lado[::-1]] + [(-63.8, 0), (-34, 0), (-26, -0.5), (4.65, -0.5), (4.65, 2.6), (5.2, 3.2), (6.0, 3.2), (6.55, 2.6), (6.55, -0.5), (26, -0.5), (34, 0), (63.8, 0)]
    frente = quadro((0.65, 0, 0), (0, -1, 0), (-1, 0, 0))
    p.chapa(fora, [circ(s * 64.6, 4.2, 1.25, 14) for s in (-1, 1)], 1.3, placa, mx=frente)
    for s in (-1, 1):
        lado_ = quadro((s * 0.67, 0, 0), (0, s, 0), (s, 0, 0))
        meio = -s * 5.6
        for a, b in ((-63.8, meio - 1.25), (meio + 1.25, 63.8)):
            p.chapa(ret(a, 0.05, b, 2.0), [], 0.02, contato, mx=lado_, so_topo=True, uv=lambda x, y, z: (x * 2.1 / 0.85, y))
        # Os chips e a manta térmica, que aparecem entre a placa e o alumínio.
        p.caixa((s * 1.45, 0, 17.6), (1.6, 124, 25.6), mat("manta do pente", 0.035, 0.8), 0)

    # As duas chapas de alumínio: largas em cima, estreitas onde passam as travas, com o rebaixo no meio de baixo.
    corpo = [(-62.6, 4.53), (-12.26, 4.53), (-11.8, 5.1), (-12.26, 5.88), (11.95, 5.88), (11.5, 5.1), (11.95, 4.53), (62.6, 4.53), (63.44, 5.3), (63.44, 21.9), (67.4, 26.37), (67.4, 35.36), (-67.4, 35.36), (-67.4, 26.37), (-63.44, 21.9), (-63.44, 5.3)]
    for s in (-1, 1):
        face = quadro((s * (G - 1.1), 0, 0), (0, s, 0), (s, 0, 0))
        p.chapa(corpo, [], 1.1, chapa, mx=face)
        for x0, y0, x1, y1 in LOSANGOS:
            c = math.hypot(x1 - x0, y1 - y0)
            nx, ny = (y0 - y1) / c * 0.17, (x1 - x0) / c * 0.17
            p.chapa([(x0 - nx, y0 - ny), (x1 - nx, y1 - ny), (x1 + nx, y1 + ny), (x0 + nx, y0 + ny)], [], 1.13, linha, mx=face, so_topo=True)
        p.marca("asgard", 22.16, mat("letra branca do pente", 0.74, 0.5), face @ mover(-0.55, 18.88, 0.98), esp=0.18)
        # A ponta fechada, onde as duas chapas se encontram e a língua do guia de luz aparece.
        p.caixa((0, s * 66.75, 30.87), (2 * (G - 1.1), 1.2, 8.9), chapa, 0)
        p.caixa((0, s * 67.36, 30.9), (3.4, 0.5, 3.1), aceso, 0, t=lambda x, y, z, s=s: fila(s * 67.36))

    # O guia de luz, leitoso: as pontas em rampa, o rebaixo do meio e as arestas de cima quebradas.
    cheio = [(-67.76, 35.36), (67.76, 35.36), (67.76, 36.6), (62.6, 41.8), (15.4, 41.8), (13.25, 40.23), (-13.5, 40.23), (-15.2, 41.8), (-62.6, 41.8), (-67.76, 36.6)]
    baixo = [(-67.76, 35.36), (67.76, 35.36), (67.76, 36.2), (62.2, 40.8), (15.1, 40.8), (12.95, 39.23), (-13.2, 39.23), (-14.9, 40.8), (-62.2, 40.8), (-67.76, 36.2)]
    n = len(cheio)
    for s in (-1, 1):
        p.chapa([(s * y, z) for y, z in baixo][::s], [], 0.02, aceso, mx=quadro((s * (G - 0.02), 0, 0), (0, s, 0), (s, 0, 0)), so_topo=True, t=lambda x, y, z, s=s: fila(s * x))
    fatias = [(-G, baixo), (-G + 1.0, cheio), (G - 1.0, cheio), (G, baixo)]
    vs = [(x, y, z) for x, c in fatias for y, z in c]
    fs = [(q * n + i, q * n + (i + 1) % n, (q + 1) * n + (i + 1) % n, (q + 1) * n + i) for q in range(3) for i in range(n)]
    p.malha(vs, [f[::-1] for f in fs], aceso, t=lambda x, y, z: fila(y))
    p.marca("asgard", 20.5, mat("letra do pente", (0.20, 0.006, 0.006), 0.5), quadro((0, 0, 40.17), (0, 1, 0), (0, 0, 1)), esp=0.12)
    return p