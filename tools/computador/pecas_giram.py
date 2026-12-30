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
    """A do radiador: moldura quadrada de cantos cortados, com estrias, e pás brancas acesas pelo miolo."""
    p = Peca(nome, mx)
    q, c = 60.0, 7.0
    fora = [(-q + c, -q), (q - c, -q), (q, -q + c), (q, q - c), (q - c, q), (-q + c, q), (-q, q - c), (-q, -q + c)]
    furos = [circ(52.5 * sx, 52.5 * sy, 2.4, 16) for sx in (-1, 1) for sy in (-1, 1)]
    boca = circ(0, 0, 57.6, 96)
    for z, e in ((0, 4.2), (20.8, 4.2)):
        p.chapa(fora, [boca] + furos, e, PLAST, mx=mover(z=z))
    p.torno([(57.6, 0), (59.2, 2), (59.2, 23), (57.6, 25)], PLAST, lados=96, fecha=False)
    p.torno([(57.6, 25), (57.0, 24.4), (57.4, 13), (57.0, 0.6), (57.6, 0)], PLAST2, lados=96)
    for g in range(4):
        G = Matrix.Rotation(g * PI / 2, 4, "Z")
        # Paredes recuadas e as estrias dos cantos.
        p.caixa(G @ Vector((58.6, 0, 12.5)), (2.4, 84, 17) if g % 2 == 0 else (84, 2.4, 17), PLAST2, 0.4)
        for i in range(5):
            p.caixa((0, 0, 0), (17 - i * 1.4, 0.9, 0.6), PLAST2, 0.2, giro=G @ mover(38 + i * 2.6, 57.4 - i * 2.4, 25.1) @ rot(-21, "Z"))
        for i in range(2):
            p.caixa((0, 0, 0), (0.9, 12, 0.6), PLAST2, 0.2, giro=G @ mover(57.6 - i * 2, 30 + i * 3, 25.1) @ rot(18, "Z"))
    p.cil((0, 0, 0), 20, 3.0, PLAST, lados=48, chanfro=0.8)
    for i in range(5):
        a = rad(72 * i + 20)
        p.caixa((38.5 * cos(a), 38.5 * sin(a), 2.0), (40, 4.6, 3.0), PLAST, 0.6, giro=Matrix.Rotation(a, 4, "Z"))
    p.marca("aguia", 9, CINZA, mover(y=3, z=-0.02) @ rot(180, "Y"))
    p.marca("aorus", 17, CINZA, mover(y=-7, z=-0.02) @ rot(180, "Y"))
    return p


def rotor_aorus(nome, mx, luz):
    p = Peca(nome, mx)
    leite = mat("pa " + luz, 0.60, 0.42, luz=luz, forca=0.55)
    pas(p, leite, 9, 19.5, 56.0, 62, 33, 14, 13, 13.5, 2.0, serra=1.0, radiais=18, curva=1.25)
    p.torno([(19.5, 4), (21.0, 5), (21.0, 18), (19.6, 21), (17.6, 22), (17.2, 21.6)], leite, lados=64, t=lambda x, y, z: angulo(x, y))
    p.torno([(17.2, 21.5), (17.0, 22.2), (16.2, 22.2), (0, 22.2)], PLAST2, lados=64)
    for r in (16.3, 15.2, 14.5):
        p.torno([(r, 22.2), (r, 22.35), (r - 0.35, 22.35), (r - 0.35, 22.2)], ACO_CLARO, lados=64)
    p.marca("aguia", 15, CINZA, mover(x=0.5, z=22.25))
    return p


def bomba(mx, luz):
    """AORUS WATERFORCE II: copo com anéis, tampa de cantos altos e o visor espelhado. Frente em +z, de 0 a 65."""
    p = Peca("bomba", mx)
    p.torno([(0, 0), (31, 0), (32, 0.6), (32, 3)], COBRE, lados=64)
    p.torno([(36.0, 2.5), (38.2, 3), (38.2, 7.6), (37.4, 8.4), (34.6, 8.6), (34.6, 12), (35.2, 12.6)], PLAST, lados=96)
    for i in range(7):
        z = 12.6 + i * 2.6
        p.torno([(35.2, z), (35.2, z + 1.5), (34.2, z + 1.8), (34.2, z + 2.3), (35.2, z + 2.6)], PLAST, lados=96, liso=False)
    p.torno([(35.2, 30.8), (35.8, 31.4), (35.8, 47), (35.4, 48.4), (34.8, 48.8)], PLAST, lados=96)
    # Tampa: redonda embaixo, com três faces planas que sobem até a borda do visor.
    n, vs, fs = 96, [], []
    def raio(a, k):
        lobo = max(cos(((a / TAU * 3) % 1 - 0.5) * PI * 0.96), 0.0)
        return 35.8 + k * (1.6 * lobo - 0.6)
    perfil = [(49.2, 1.0, 0.0), (52, 1.0, 0.5), (58, 1.0, 1.0), (62.6, 1.0, 0.9), (64.2, 0.965, 0.6), (64.6, 0.90, 0.2), (63.4, 0.855, 0.0), (61.6, 0.845, 0.0)]
    for z, enc, k in perfil:
        vs += [(raio(TAU * i / n, k) * enc * cos(TAU * i / n), raio(TAU * i / n, k) * enc * sin(TAU * i / n), z) for i in range(n)]
    for q in range(len(perfil) - 1):
        fs += [(q * n + i, q * n + (i + 1) % n, (q + 1) * n + (i + 1) % n, (q + 1) * n + i) for i in range(n)]
    p.malha(vs, fs, PLAST, liso=True)
    for g in range(3):
        for i in range(4):
            a = rad(g * 120 + 60 + (i - 1.5) * 9)
            p.caixa((36.2 * cos(a), 36.2 * sin(a), 57 - abs(i - 1.5)), (1.0, 0.8, 9), PLAST2, 0.2, giro=Matrix.Rotation(a, 4, "Z") @ rot(24, "X"))
    p.torno([(30.4, 61.4), (0, 61.4)], mat("visor da bomba", 0.010, 0.05, verniz=1.0), lados=96)
    aceso = mat("luz bomba", 0.4, 0.3, luz=luz)
    anel = lambda x, y, z: angulo(x, y)
    for i in range(3):
        a = rad(100 - 120 * i)
        p.torno([(27.6, 61.6), (27.6, 61.9), (25.4, 61.9), (25.4, 61.6)], aceso, a0=a - rad(74), a1=a, lados=36, t=anel)
        for r in (27.5, 26.3):
            p.torno([(r, 61.6), (r, 61.9), (r - 0.55, 61.9), (r - 0.55, 61.6)], aceso, a0=a + rad(3), a1=a + rad(43), lados=20, t=anel)
    p.marca("aguia", 23, aceso, mover(x=1.2, y=4.6, z=61.7))
    p.marca("aorus", 21, aceso, mover(x=-1, y=-12.5, z=61.7))
    p.caixa((0, 0, 0), (46, 0.5, 0.2), aceso, 0.05, giro=mover(x=1, y=-1, z=61.7) @ rot(-62, "Z"))
    # Suporte AM4: um braço para cada furo da placa (54 x 90 mm), com o parafuso de mola e a cabeça em quatro gomos.
    p.torno([(33.8, 6.4), (36.8, 6.4), (36.8, 9.6), (33.8, 9.6)], PLAST, lados=64, fecha=True)
    for sx in (-1, 1):
        for sy in (-1, 1):
            braco = [(8, 32.5), (30, 17), (35.5, 40), (33.5, 49.5), (27.5, 52), (21.5, 49.5)]
            p.chapa([(x * sx, y * sy) for x, y in braco], [circ(27.4 * sx, 45.2 * sy, 2.3, 14)], 3, PLAST, mx=mover(z=6.5))
            x, y = 27.4 * sx, 45.2 * sy
            p.cil((x, y, 1), 2.4, 9, ACO_CLARO, lados=18)
            p.cil((x, y, 10), 5.6, 5.4, ACO_CLARO, lados=30, chanfro=0.9)
            for g in range(4):
                p.caixa((0, 0, 0), (1.6, 5.2, 0.4), PLAST2, 0.1, giro=mover(x, y, 15.4) @ rot(45 + 90 * g, "Z") @ mover(0, 3.0))
    return p


def radiador(mx):
    """394 x 119 x 27, deitado: comprimento em x, largura em y, z para cima. O lado dos tubos é o -x."""
    p = Peca("radiador", mx)
    L, A, H = 394.0, 119.0, 27.0
    p.caixa((-L / 2 + 13, 0, H / 2), (26, A, H), PLAST, 1.6)
    p.caixa((L / 2 - 9, 0, H / 2), (18, A, H), PLAST, 1.6)
    for s in (-1, 1):
        p.caixa((4, s * (A / 2 - 1.2), H / 2), (L - 44, 2.4, H), PLAST, 0.5)
        for i in range(3):
            for dx in (-52.5, 52.5):
                for z in (0.6, H - 0.6):
                    p.caixa((4 + (i - 1) * 121 + dx, s * (A / 2 - 6), z), (13, 10, 1.2), PLAST, 0.4)
                    p.cil((4 + (i - 1) * 121 + dx, s * (A / 2 - 7), z - 0.7 if z > 5 else z - 0.7), 1.9, 1.4, ACO_CLARO, lados=14, chanfro=0.2)
    aletas = mat("aletas do radiador", 0.045, 0.42, 0.7, padrao=SERPENTINA)
    canais = 13
    passo = (A - 12) / (canais - 1)
    for i in range(canais):
        y = -A / 2 + 6 + i * passo
        p.caixa((4, y, H / 2), (L - 44, 2.0, 21), ALU, 0)
        if i < canais - 1:
            for z in (3.6, H - 3.6):
                p.chapa(ret(-L / 2 + 26, y + 1, L / 2 - 18, y + passo - 1), [], 0.1, aletas, mx=mover(z=z) if z > 5 else quadro((0, 2 * y + passo, z), (1, 0, 0), (0, 0, -1)), so_topo=True)
    for y in (-14, 12):
        p.cil((-L / 2 + 9, y, 1), 8.0, 9, PLAST, eixo="-z", lados=28)
        p.cil((-L / 2 + 9, y, -7), 6.9, 9, ACO_CLARO, eixo="-z", lados=28)
    return p


def pente(nome, mx, luz):
    """Asgard Valkyrie: 133 de comprido em y, em pé em z, com a barra difusora no topo."""
    p = Peca(nome, mx)
    p.caixa((0, 0, 9), (1.3, 133, 30), mat("placa do pente", (0.010, 0.011, 0.014), 0.45), 0.1)
    p.caixa((0, 0, -4), (1.4, 128, 4), OURO, 0.1)
    corpo = mat("dissipador do pente", 0.060, 0.36, 0.85)
    for s in (-1, 1):
        p.chapa([(-66, 5), (66, 5), (66, 33), (60, 38.5), (-60, 38.5), (-66, 33)], [], 1.4, corpo, mx=quadro((s * 1.6, 0, 0), (0, 1, 0), (s, 0, 0)))
        for i in range(3):
            p.caixa((s * 3.2, -34 + i * 34, 20), (0.6, 24, 2.2), PLAST2, 0.2, giro=rot(28, "X"))
        p.texto("ASGARD", 5, CINZA, quadro((s * 3.05, 0, 30), (0, s, 0), (s, 0, 0)))
    aceso = mat("luz " + luz, 0.5, 0.4, luz=luz)
    p.caixa((0, 0, 41.0), (6.8, 131, 6.4), aceso, 1.6, t=lambda x, y, z: min(max(0.5 - y / 131, 0), 1))
    p.texto("Asgard", 3.6, mat("letra do pente", 0.10, 0.5), quadro((0, 4, 44.22), (0, -1, 0), (0, 0, 1)), fonte="segoeui.ttf", esticado=1.12)
    return p
