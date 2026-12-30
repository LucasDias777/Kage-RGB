# A placa de vídeo PNY RTX 4070 Ti XLR8 e os cabos que ficam à vista.
from base import *
from pecas_giram import angulo, pas
from placa_mae import *

# ---- PNY RTX 4070 Ti XLR8 ----
GX, GY, GZ, GL, GA = -227.0, 57.0, 235.0, 332.0, 123.0  # começo, borda do encaixe, topo do espelho, comprimento e altura
FACE = 168.5  # z da face das ventoinhas
CASCO = mat("casco da placa", 0.022, 0.40)
CASCO2 = mat("casco claro", 0.055, 0.42, 0.3)
ESPELHO = mat("espelho da placa", 0.030, 0.34, 0.85, padrao=ESCOVADO)
ALETAS = mat("aletas da placa", 0.26, 0.34, 1.0, padrao=ALETA)
LUZ_P = mat("luz placa", 0.45, 0.35, luz="placa", forca=1.1)
VERMELHO = mat("vermelho xlr8", (0.62, 0.012, 0.018), 0.4)

VENT = [(GX + 57.8, GY - 62), (GX + 166, GY - 62), (GX + 274.2, GY - 62)]


def baixo(x, y, z=FACE):
    """Quadro da face das ventoinhas, olhando de baixo: x local para a frente do gabinete, y local para a porta."""
    return quadro((x, y, z), (1, 0, 0), (0, 0, -1))


def placa_video():
    p = Peca("placa de video", grade=11)
    # Casco: contorno com cantos cortados e três bocas; as faixas em relevo nas pontas.
    cont = [(6, 0), (GL - 6, 0), (GL, 8), (GL, 34), (GL - 3, 42), (GL - 3, GA - 42), (GL, GA - 34), (GL, GA - 8), (GL - 7, GA), (6, GA), (0, GA - 8), (0, 8)]
    B = quadro((GX, GY, FACE), (1, 0, 0), (0, 0, -1))
    c3 = [(x - GX, GY - y) for x, y in VENT]
    p.chapa(cont, [circ(x, y, 51.4, 72) for x, y in c3], 9, CASCO, mx=B @ mover(z=-9))
    for x, y in c3:
        p.torno([(51.4, 0), (50.8, 0.5), (50.6, -3), (51.0, -24), (51.6, -24)], PLAST2, mx=B @ mover(x, y), lados=72)
        p.torno([(50.6, -20.5), (0, -20.5)], ALETAS, mx=B @ mover(x, y), lados=48, uv=lambda a, b, c: (a, b))
    # Relevo do casco: planos inclinados junto das ventoinhas das pontas.
    for q in ([(3, 10), (3, 34), (40, 14), (62, 3), (8, 3)], [(3, GA - 28), (3, GA - 10), (9, GA - 3), (70, GA - 3), (34, GA - 14)], [(GL - 62, 3), (GL - 8, 3), (GL - 3, 9), (GL - 3, 32), (GL - 30, 14)], [(GL - 70, GA - 3), (GL - 9, GA - 3), (GL - 3, GA - 10), (GL - 6, GA - 30), (GL - 30, GA - 16)], [(120, 3), (212, 3), (190, 9), (142, 9)], [(120, GA - 3), (212, GA - 3), (190, GA - 9), (142, GA - 9)]):
        p.chapa(q, [], 1.2, CASCO2, mx=B)
    # Os quatro braços do X: três barras cada, do miolo para a ponta.
    cx, cy = c3[1]
    for sx in (-1, 1):
        for sy in (-1, 1):
            q = [(sx * 34, sy * 40), (sx * 46, sy * 24), (sx * 103, sy * 61.5), (sx * 68, sy * 61.5)]
            p.chapa([(cx + a, cy + b) for a, b in q], [], 0.7, PLAST2, mx=B)
            for a, fim in ((44, 71), (36, 81.5), (28, 92)):
                x0, y0 = 53.4 * cos(rad(a)), 53.4 * sin(rad(a))
                x1, y1 = fim, 61.2
                L = math.hypot(x1 - x0, y1 - y0)
                dx, dy = (x1 - x0) / L, (y1 - y0) / L
                nx, ny, w = -dy * 1.9, dx * 1.9, 6
                vs, ps = [], []
                for i in range(w + 1):
                    k = i / w
                    X, Y = x0 + dx * L * k, y0 + dy * L * k
                    for s in (-1, 1):
                        yy = min(Y + s * ny, 61.4)
                        vs.append((cx + sx * (X + s * nx), cy + sy * yy, 1.5))
                fs = [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(w)]
                n = len(vs)
                vs += [(a_, b_, 0.6) for a_, b_, _ in vs]
                fs += [(2 * i, n + 2 * i, n + 2 * i + 2, 2 * i + 2) for i in range(w)] + [(2 * i + 1, 2 * i + 3, n + 2 * i + 3, n + 2 * i + 1) for i in range(w)] + [(0, 1, n + 1, n), (2 * w, n + 2 * w, n + 2 * w + 1, 2 * w + 1)]
                if sx * sy < 0:
                    fs = [f[::-1] for f in fs]
                ax, ay = cx + sx * x0, cy + sy * y0
                p.malha(vs, fs, LUZ_P, mx=B, t=lambda x, y, z, ax=ax, ay=ay, L=L: min(math.hypot(x - ax, y - ay) / L, 1))
    # Lateral do casco (o lado da porta e o do encaixe) e a barriga.
    y1 = GY - GA
    p.chapa([(0, 0), (GL, 0), (GL, 17), (GL - 26, 23), (252, 23), (244, 17), (166, 17), (156, 25), (84, 25), (76, 20), (0, 20)], [], 2.2, CASCO, mx=na_porta(GX, y1 + 2.0, FACE + 0.5))
    p.chapa([(-GL, 0), (0, 0), (0, 20), (-GL, 20)], [], 2, CASCO, mx=na_tampa(GX, GY - 2.0, FACE + 0.5) )
    p.chapa(ret(y1 + 7, 0, GY - 7, 18), [], 1.6, CASCO, mx=na_frente(GX + GL - 2.6, 0, FACE + 0.5))
    # Dissipador em dois blocos de aletas, com os tubos de cobre niquelado.
    def aletas(x0, x1, z0, z1, ya, yb):
        p.caixa((GX + (x0 + x1) / 2, (ya + yb) / 2, (z0 + z1) / 2), (x1 - x0, abs(ya - yb), z1 - z0), ALETAS, 0)
    aletas(10, 66, FACE + 14, GZ - 8, GY - 4, y1 + 3)
    aletas(66, 128, FACE + 14, GZ - 11, GY - 4, y1 + 5)
    aletas(162, 322, FACE + 14, GZ - 5, GY - 4, y1 + 3)
    for i in range(4):
        y = y1 + 8 + i * 9
        p.tubo([(GX + 124, y, GZ - 22 - i * 2), (GX + 138, y, GZ - 24 - i * 3), (GX + 150, y - 1, GZ - 34 - i * 3), (GX + 166, y, GZ - 36 - i * 3)], 3.0, PRATA, lados=10, passos=6)
    for x in (6, GL - 7):
        for i in range(3):
            p.cil((GX + x, y1 + 7, FACE + 26 + i * 10), 2.4, 2.5, PRATA, eixo="x" if x > 50 else "-x", lados=14)
    # A placa de circuito e o espelho de cima, com a abertura do fluxo e a seta.
    p.caixa((GX + 85, GY - 60, GZ - 6), (166, 116, 1.6), PCB, 0)
    E = quadro((GX, GY, GZ - 2), (1, 0, 0), (0, 0, 1))  # y local volta para a placa-mãe; a porta fica em y negativo
    abertura = [(214, -10), (310, -10), (310, -GA + 12), (214, -GA + 12)]
    entrada = [(116, -GA - 1), (116, -GA + 16), (124, -GA + 24), (152, -GA + 24), (160, -GA + 16), (160, -GA - 1)]
    fora = [(2, -2), (6, 0), (GL - 4, 0), (GL + 2, -5), (GL + 2, -GA + 4), (GL - 4, -GA - 1)] + entrada[::-1] + [(8, -GA - 1), (2, -GA + 5)]
    p.chapa(fora, [abertura, circ(118, -56, 21, 8)], 2, ESPELHO, mx=E)
    seta = [(214, -10), (250, -10), (296, -GA / 2), (250, -GA + 12), (214, -GA + 12), (258, -GA / 2)]
    p.chapa(seta, [], 1.6, ESPELHO, mx=E @ mover(z=-0.6))
    for i in range(5):
        a, b = seta[i], seta[i + 1]
        d = Vector((b[0] - a[0], b[1] - a[1])).normalized() * 0.35
        p.chapa([(a[0] - d.y, a[1] + d.x), (b[0] - d.y, b[1] + d.x), (b[0] + d.y, b[1] - d.x), (a[0] + d.y, a[1] - d.x)], [], 0.06, BRANCO, mx=E @ mover(z=1.0), so_topo=True)
    for q in ([(166, -8), (176, -8), (150, -34), (150, -29)], [(180, -8), (184, -8), (152, -40), (152, -36)], [(78, -GA + 6), (82, -GA + 6), (92, -GA + 24), (86, -GA + 24), (92, -GA + 40), (89, -GA + 40), (80, -GA + 20), (86, -GA + 20)]):
        p.chapa(q, [], 0.05, CINZA, mx=E @ mover(z=2.0), so_topo=True)
    # O suporte em cruz do processador gráfico.
    for g in range(4):
        G = E @ mover(118, -56, 2) @ rot(45 + 90 * g, "Z")
        p.chapa([(17, -7), (30, -3.6), (40, -4.6), (44, 0), (40, 4.6), (30, 3.6), (17, 7)], [], 1.4, PRATA, mx=G)
        p.cil(tuple((G @ mover(39, 0, 1.2)).translation), 3.2, 1.8, ACO_CLARO, lados=18)
    p.torno([(18, 0), (18, 1.4), (24, 1.4), (24, 0)][::-1], PRATA, mx=E @ mover(118, -56, 2), lados=8, liso=False)
    p.caixa((GX + 118, GY - 56, GZ - 3), (30, 30, 2), PCB, 0)
    r = random.Random(9)
    for _ in range(26):
        p.caixa((GX + 118 + r.uniform(-12, 12), GY - 56 + r.uniform(-12, 12), GZ - 1.4), (3, 1.8, 1.2), r.choice((CAPAC, CHIP)), 0)
    p.marca("pny", 30, BRANCO, E @ mover(30, -34, 2.0))
    p.marca("xlr8", 34, BRANCO, E @ mover(38, -54, 2.0))
    p.texto("GAMING", 2.4, CINZA, E @ mover(44, -65, 2.0), esticado=1.8)
    p.marca("geforce", 78, BRANCO, E @ mover(196, -60, 2.0) @ rot(90, "Z"))
    for x, y in ((20, -10), (20, -112), (70, -8), (96, -112), (168, -20), (190, -112), (206, -8), (322, -10), (322, -112), (60, -78)):
        p.cil(tuple((E @ mover(x, y, 1.9)).translation), 2.6, 0.8, PLAST2, lados=16)
    # A borda da porta: o letreiro XLR8 aceso e o GEFORCE RTX.
    N = na_porta(GX, y1 - 0.2, FACE)
    placa = [(80, 15.5), (92, 27), (156, 27), (168, 15.5), (156, 4), (92, 4)]
    p.chapa(placa, [], 2.6, PLAST2, mx=N)
    p.chapa([(82.2, 15.5), (93, 25.6), (155, 25.6), (165.8, 15.5), (155, 5.4), (93, 5.4)], [[(84.2, 15.5), (93.7, 24.5), (154.3, 24.5), (163.8, 15.5), (154.3, 6.5), (93.7, 6.5)]], 0.5, LUZ_P, mx=N @ mover(z=2.5), t=lambda x, y, z: 1 - 0.5 * min(max((x - 82) / 84, 0), 1))
    antes = len(p.t)
    p.marca("xlr8", 50, LUZ_P, N @ mover(124, 15.5, 2.7))
    for i in range(antes, len(p.t)):
        p.t[i] = 1 - 0.5 * min(max((p.v[i].x - GX - 82) / 84, 0), 1)
    p.marca("geforce", 74, BRANCO, N @ mover(211, 11, 0.1))
    for i in range(3):
        p.chapa([(286 + i * 11, 4), (291 + i * 11, 4), (300 + i * 11, 16), (295 + i * 11, 16)], [], 0.5, PLAST2, mx=N @ mover(z=0.1))
    # Encaixe dourado, chapa traseira com as saídas de vídeo e a grade de triângulos.
    p.chapa([(43, 0), (131, 0), (131, 11), (56, 11), (56, 9), (54, 9), (54, 11), (43, 11)], [], 1.6, OURO, mx=quadro((GX, GY - 2, GZ - 6.8), (1, 0, 0), (0, 0, 1)))
    K = atras(-230.6, 0, 0)
    p.chapa(ret(-70, GZ - 65, 27, GZ, 1), [], 1, mat("chapa da placa", 0.42, 0.36, 1.0), mx=K)
    p.chapa(ret(-60, GZ - 62, 14, GZ - 20, 1), [], 0.1, mat("chapa triangulos", 0.42, 0.36, 1.0, padrao=FURO_TRI), mx=K @ mover(z=1.0), so_topo=True)
    p.chapa(ret(-60, GZ - 62, 14, GZ - 20, 1), [], 0.1, mat("fundo da grade", 0.006, 0.8), mx=K @ mover(z=0.94), so_topo=True)
    for i in range(4):
        w = 15.6 if i < 3 else 14
        p.chapa([(-w / 2, 2.6), (w / 2, 2.6), (w / 2, -1.4), (w / 2 - 1.6, -2.8), (-w / 2, -2.8)], [], 1.2, ACO_CLARO, mx=K @ mover(-54 + i * 20, GZ - 11, 1.0))
        p.chapa([(-w / 2 + 1, 1.7), (w / 2 - 1, 1.7), (w / 2 - 1, -1.0), (w / 2 - 2, -1.9), (-w / 2 + 1, -1.9)], [], 0.1, PLAST2, mx=K @ mover(-54 + i * 20, GZ - 11, 2.15), so_topo=True)
    p.caixa((GX + 138, y1 + 16, GZ - 14), (20, 14, 9), ENCAIXE, 0.6)
    return p


def rotor_placa(nome, mx):
    """Ventoinha da placa de vídeo: sete pás largas e o adesivo XLR8."""
    p = Peca(nome, mx)
    pa = mat("pa da placa", 0.020, 0.34)
    pas(p, pa, 7, 15.5, 49.6, 68, 62, 58, -9.5, 11, 1.4, curva=1.2)
    p.torno([(16.4, -18), (16.4, -2.4), (15.6, -1.2), (14.6, -1.0), (0, -1.0)], PLAST2, lados=48)
    p.torno([(49.2, -15), (50.0, -15), (50.0, -4), (49.2, -4)][::-1], pa, lados=72, fecha=True)
    p.chapa([(-7.5, 10), (-1.5, 10), (6.5, 2.6), (-1.5, -4.8), (-7.5, -4.8), (0.2, 2.6)], [], 0.1, VERMELHO, mx=mover(0.8, 0, -0.95), so_topo=True)
    p.marca("xlr8", 16, BRANCO, mover(0, -8.4, -0.95))
    return p


def cabos():
    p = Peca("cabos")
    # O de 24 pinos em leque até a passagem, o do processador subindo.
    for i in range(12):
        z = MZ - P(0, 326)[1] + (5.5 - i) * 4.2
        k = (i - 5.5) / 5.5
        for q in (0, 1):
            x0 = MX + P(915, 0)[0] + (-2.1 if q else 2.1)
            p.tubo([(x0, MY - 9, z), (x0 + 3, MY - 24 - 3 * q, z + 1), (24, MY - 30 - 4 * q, z * 0.78 + 0.22 * 321), (29, MY - 16, 322 + k * 15), (28, MY + 6, 321 + k * 13)], 1.35, CABO, lados=6, passos=6)
    for i in range(4):
        x0 = MX + P(235, 0)[0] + (i - 1.5) * 4.2
        for q in (0, 1):
            z = MZ - P(0, 81)[1] + (2.1 if q else -2.1)
            p.tubo([(x0, MY - 9, z), (x0, MY - 24 + 3 * q, z + 3), (x0 + 2, MY - 18 + 5 * q, z + 22), (x0 + 6, MY + 4, z + 30)], 1.35, CABO, lados=6, passos=5)
    y1 = GY - GA
    # Os fios das ventoinhas da frente, que entram pelas passagens da chapa.
    for z, fim in ((356.5, 352), (236, 334), (115.5, 104)):
        for q in range(4):
            d = q * 1.3
            p.tubo([(190, 55, z + 40 - d), (195, 66, z + 38 - d), (199 - d * 0.5, 78 + d, z + 26 + (fim - z) * 0.35), (196, 88 + d * 0.6, fim + 12), (188, 91 + d * 0.6, fim), (176, 91, fim - 6)], 0.75, CABO, lados=6, passos=6)
    # O da placa de vídeo, que desce na frente do letreiro dela.
    for i in range(8):
        x = GX + 129.5 + i * 2.5
        p.tubo([(x, y1 + 10, GZ - 14), (x, y1 - 6, GZ - 15), (x - 1, y1 - 14, GZ - 30), (x - 2, y1 - 13, FACE + 8), (x + 4 + i * 0.5, y1 - 4, FACE - 14), (x + 30 + i, y1 + 40, FACE - 20 - i * 0.6), (x + 60, 40, FACE - 22), (x + 74, 86, FACE - 24)], 1.45, CABO, lados=6, passos=7)
    for z in (GZ - 36, FACE + 14):
        p.caixa((GX + 136.5, y1 - 14 + (0.4 if z > 190 else 0.8), z), (21.5, 4.4, 3.4), PLAST2, 0.6)
    return p
