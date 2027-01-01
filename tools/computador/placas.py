# A placa de vídeo PNY RTX 4070 Ti XLR8 e os cabos que ficam à vista.
from base import *
from gabinete import BAIA, TAMPA_X, TAMPA_Z
from pecas_giram import angulo, pas
from placa_mae import *

# ---- PNY RTX 4070 Ti XLR8, traçada sobre fotos retas de todos os lados ----
# Pontos dela: x a partir da chapa das saídas, y do encaixe (0) para a porta (123) e d da face das ventoinhas (0) para a chapa traseira.
GX, GY, GZ, GL, GA = -227.0, 57.0, 235.0, 332.0, 123.0  # começo, borda do encaixe, topo do espelho, comprimento e altura
FACE = 168.5  # z da face das ventoinhas
FUNDO_P = GZ - FACE
CASCO = mat("casco da placa", 0.022, 0.36)
ESPELHO = mat("espelho da placa", 0.030, 0.34, 0.85, padrao=ESCOVADO)
ALETAS = mat("aletas da placa", 0.60, 0.32, 1.0, padrao=LAMINA)
TRAVINHA = mat("trava das aletas", 0.55, 0.34, 1.0, padrao=ALETA)
NIQUEL = mat("niquel", 0.52, 0.26, 1.0)
NIQUEL_E = mat("niquel escovado", 0.36, 0.34, 0.55, padrao=ESCOVADO)
CALOR = mat("tubo de calor", (0.44, 0.40, 0.35), 0.20, 1.0)
FR4 = mat("borda da placa", (0.070, 0.085, 0.030), 0.6)
FRISO = mat("friso da placa", 0.009, 0.30, verniz=0.25)
LUZ_P = mat("luz placa", 0.45, 0.35, luz="placa", forca=1.1)
VERMELHO = mat("vermelho xlr8", (0.62, 0.012, 0.018), 0.4)
VERMELHO2 = mat("vermelho xlr8 escuro", (0.36, 0.007, 0.012), 0.4)

VENT = [(GX + 57.8, GY - 62), (GX + 166, GY - 62), (GX + 274.2, GY - 62)]
BOCA = 52.6  # raio do recorte do casco em volta de cada ventoinha
BOCAS = [(x - GX, GY - y) for x, y in VENT]


def baixo(x, y, z=FACE):
    """Quadro da face das ventoinhas, olhando de baixo: x local para a frente do gabinete, y local para a porta."""
    return quadro((x, y, z), (1, 0, 0), (0, 0, -1))


def gp(x, y, d):
    return Vector((GX + x, GY - y, FACE + d))


def quad(p, pts, m, fora, uv=None, t=None):
    """Uma face solta, virada para o lado de `fora` (direção em x, y, d da placa)."""
    vs = [gp(*q) for q in pts]
    n = (vs[1] - vs[0]).cross(vs[2] - vs[0])
    if n.length < 1e-6:
        n = (vs[2] - vs[0]).cross(vs[3] - vs[0])
    f = tuple(range(len(vs)))
    if n.dot(Vector((fora[0], -fora[1], fora[2]))) < 0:
        f = f[::-1]
    p.malha([tuple(v) for v in vs], [f], m, uv=uv, t=t)


def faceta(p, pts, m, saia=6.0, passo=11.0):
    """Um plano (ou uma dobra) do casco: pontos em x, y, d, já sem as bocas das ventoinhas e com as bordas descendo `saia` mm."""
    xy = [Vector(q[:2]) for q in pts]
    partes = [tuple(t) for t in tessellate_polygon([[Vector((x, y, 0)) for x, y in xy]])]
    todos, arestas = [], []

    def laco(l):
        o = len(todos)
        todos.extend(Vector(q) for q in l)
        arestas.extend((o + i, o + (i + 1) % len(l)) for i in range(len(l)))

    curto = []
    for i, a in enumerate(xy):
        b = xy[(i + 1) % len(xy)]
        n = max(1, math.ceil((b - a).length / passo))
        curto += [a.lerp(b, j / n) for j in range(n)]
    laco(curto)
    for a, b, c in partes:
        for i, j in ((a, b), (b, c), (c, a)):
            if (i - j) % len(xy) not in (1, len(xy) - 1):
                o = len(todos)
                todos.extend((xy[i], xy[j]))
                arestas.append((o, o + 1))
    x0, x1, y0, y1 = min(q.x for q in xy), max(q.x for q in xy), min(q.y for q in xy), max(q.y for q in xy)
    perto = [c for c in BOCAS if x0 - BOCA < c[0] < x1 + BOCA and y0 - BOCA < c[1] < y1 + BOCA]
    for c in perto:
        laco(circ(*c, BOCA, 72))
    j = 0
    y = y0 + passo / 2
    while y < y1:
        x = x0 + (passo / 2 if j % 2 else passo)
        while x < x1:
            todos.append(Vector((x, y)))
            x += passo
        y, j = y + passo * 0.866, j + 1
    v, _, fs, _, _, _ = delaunay_2d_cdt(todos, arestas, [], 0, 1e-4)

    def dono(q):
        for t in partes:
            a, b, c = (xy[i] for i in t)
            k = (b - a).cross(c - a)
            r, s = (b - a).cross(q - a) / k, (q - a).cross(c - a) / k
            if r >= -1e-6 and s >= -1e-6 and r + s <= 1 + 1e-6:
                return t
        return None

    def fundo(t, q):
        a, b, c = (Vector(pts[i]) for i in t)
        n = (b - a).cross(c - a)
        return a.z - (n.x * (q.x - a.x) + n.y * (q.y - a.y)) / n.z

    vs, ix, faces, lados = [], {}, [], {}
    for f in fs:
        meio = sum((v[i] for i in f), Vector((0, 0))) / len(f)
        if any((meio - Vector(c)).length < BOCA - 0.03 for c in perto):
            continue
        t = dono(meio)
        if t is None:
            continue
        novo = []
        for i in f:
            if (t, i) not in ix:
                ix[t, i] = len(vs)
                vs.append((v[i].x, v[i].y, fundo(t, v[i])))
            novo.append(ix[t, i])
        if sum(v[f[i - 1]].cross(v[f[i]]) for i in range(len(f))) < 0:
            novo, f = novo[::-1], f[::-1]
        faces.append(novo)
        for i in range(len(f)):
            lados[f[i - 1], f[i]] = (novo[i - 1], novo[i])
    B = quadro((GX, GY, FACE), (1, 0, 0), (0, 0, -1))
    p.malha([(x, y, -d) for x, y, d in vs], faces, m, mx=B)
    if saia:
        borda = [q for k, q in lados.items() if k[::-1] not in lados]
        w = []
        for a, b in borda:
            w += [(vs[a][0], vs[a][1], -vs[a][2]), (vs[a][0], vs[a][1], -vs[a][2] - saia), (vs[b][0], vs[b][1], -vs[b][2] - saia), (vs[b][0], vs[b][1], -vs[b][2])]
        p.malha(w, [(i, i + 1, i + 2, i + 3) for i in range(0, len(w), 4)], m, mx=B)


def parede(p, pts, m, aba=2.2):
    """A borda do casco, de pé: cada ponto em x, y, com o d de cima e o de baixo; embaixo ela dobra para dentro."""
    pts = [(x + (0.25 if x > GL / 2 else -0.25), *r) for x, *r in pts]  # um tico para fora das bordas dos planos, que ficam no mesmo lugar
    for a, b in zip(pts, pts[1:]):
        fora = Vector((b[1] - a[1], a[0] - b[0], 0))
        if fora.dot(Vector(((a[0] + b[0]) / 2 - GL / 2, ((a[1] + b[1]) / 2 - GA / 2) * 2.6, 0))) < 0:
            fora = -fora
        quad(p, [(a[0], a[1], a[2]), (b[0], b[1], b[2]), (b[0], b[1], b[3]), (a[0], a[1], a[3])], m, fora)
        n = fora.normalized() * aba
        quad(p, [(a[0], a[1], a[3]), (b[0], b[1], b[3]), (b[0] - n.x, b[1] - n.y, b[3]), (a[0] - n.x, a[1] - n.y, a[3])], m, (0, 0, 1))


def casco(p):
    """O casco facetado: cada plano visto nas fotos, com a dobra dele, e as quatro laterais."""
    # Ponta das saídas: o canto da porta, o rasgo escuro, os dois degraus, a faixa lisa e o canto do encaixe.
    faceta(p, [(-0.5, 100, 2.2), (1, 118, 5), (8, 123, 4.6), (53, 123.6, 0.6), (59, 119.6, 0.4), (16, 105, 0.2)], CASCO)
    faceta(p, [(53, 123.6, 0.6), (69, 112.5, 0.6), (60, 108, 0.6), (59, 119.6, 0.4)], CASCO)
    faceta(p, [(16, 105, 0.6), (59, 119.6, 0.6), (60, 108, 4.6), (45, 106, 4.6), (21, 99.6, 4.6)], BRILHO, 2)
    faceta(p, [(-0.5, 100, 2.2), (16, 105, 0.4), (21, 99.6, 4.2), (30, 95, 4.2), (21, 97, 4.0), (2, 89, 4.0)], CASCO)
    faceta(p, [(2, 89, 1.8), (21, 97, 1.8), (30, 90, 1.8), (14, 84, 1.8), (8.5, 82, 1.8), (0, 79, 1.8)], CASCO)
    faceta(p, [(-0.5, 78, 0.6), (8.5, 81.4, 0.6), (20, 80, 0.6), (20, 32, 0.6), (17, 28.8, 0.6), (1.5, 20.4, 0.6)], CASCO)
    faceta(p, [(1.5, 19.8, 2.0), (17, 28.2, 2.0), (26, 26, 2.0), (23, 22, 2.0), (-1, 9.2, 2.0)], CASCO)
    faceta(p, [(-1, 8.5, 3.0), (23, 21.4, 0.3), (40, 20, 0.3), (57.8, 14, 0.3), (70, 10, 0.3), (54, 0.2, 2.4), (6, 0.3, 2.7), (-1.2, 5.3, 3.6)], CASCO)
    # Os blocos do meio, na porta e no encaixe (um é o outro girado meia volta).
    for gira in (False, True):
        g = (lambda x, y, d: (GL - x, GA - y, d)) if gira else (lambda x, y, d: (x, y, d))
        for q in ([(98, 123.2, 2.6), (110, 123.2, 5.4), (161, 122.6, 6.0), (137, 118.3, 0.5), (105, 118.3, 0.5)],
                  [(105, 118.3, 0.5), (137, 118.3, 0.5), (122, 110.4, 0.5), (133, 101.5, 0.5)],
                  [(137, 118.3, 0.5), (161, 122.6, 6.0), (122, 110.4, 0.5)],
                  [(122, 110.4, 0.5), (161, 122.6, 6.0), (167, 115.7, 0.5), (166, 108, 0.5), (140, 98, 0.5), (133, 101.5, 0.5)],
                  [(161, 122.6, 6.0), (220, 123.5, 0.8), (213, 121.4, 0.5), (167, 115.7, 0.5)],
                  [(167, 115.7, 0.5), (213, 121.4, 0.5), (220, 123.5, 0.8), (233, 122.9, 1.6), (199, 101.5, 0.5), (190, 100, 0.5), (166, 108, 0.5)]):
            faceta(p, [g(*k) for k in q], CASCO)
    # O miolo de cada X, entre duas ventoinhas, com o vinco no meio.
    for e in (lambda x: x, lambda x: GL - x):
        faceta(p, [(e(x), y, 0.7) for x, y in ((100, 90.6), (117, 80.2), (124, 66), (124, 61.6), (100, 58))], CASCO)
        faceta(p, [(e(x), y, 1.2) for x, y in ((100, 57.6), (124, 61.2), (124, 58), (117, 43.8), (100, 33.4))], CASCO)
    # Uma chapa por baixo de tudo: nas emendas dos planos não passa luz.
    p.chapa([(2, 6), (9, 1.6), (322, 2.6), (328, 9), (328.6, 24), (327.6, 35), (328, 112), (323, 121), (9, 121), (2, 116)], [circ(*c, BOCA, 72) for c in BOCAS], 1.0, PLAST2, mx=quadro((GX, GY, FACE + 9.6), (1, 0, 0), (0, 0, -1)))
    # Ponta da frente do gabinete: o canto da porta, o rasgo, o degrau, a faixa lisa e as três dobras do canto do encaixe.
    faceta(p, [(276, 122.7, 2.6), (263, 112.5, 0.4), (274, 108, 0.4), (300, 98, 0.4), (308, 103, 0.8), (330.7, 115.2, 2.2), (330.7, 118, 3.0), (324, 122.7, 3.0)], CASCO)
    faceta(p, [(308, 102, 3.2), (300, 95, 3.2), (314, 95.4, 3.2), (329.4, 103.6, 3.2), (329.2, 110, 3.2), (330.4, 114.4, 3.2)], CASCO)
    faceta(p, [(314, 94.8, 1.4), (300, 90, 1.4), (310, 62, 1.4), (315, 44, 1.4), (323, 42.4, 1.4), (331.3, 46, 1.8), (329.5, 51, 1.9), (329.5, 103, 1.9)], CASCO)
    faceta(p, [(323, 42, 1.4), (312, 40, 1.4), (308, 30, 3.8), (318, 30.6, 4.2), (329, 35, 6.5), (331.3, 45.4, 1.8)], CASCO)
    faceta(p, [(318, 30.6, 4.2), (306, 30, 2.2), (290, 18, 0.9), (285, 10.8, 0.9), (274, 4.9, 0.4), (332.5, 24.7, 0.6), (329, 35, 6.5)], CASCO)
    faceta(p, [(262, 10.6, 0.4), (274, 14, 0.4), (285, 10.8, 0.9), (274, 4.9, 0.4), (279, 0.4, 0.6)], CASCO)
    faceta(p, [(279, 0.4, 0.6), (322, 1.6, 7.4), (328.7, 6.5, 8.4), (332.5, 24.7, 0.6), (274, 4.9, 0.4)], CASCO)

    # As laterais compridas são chapas recortadas; as pontas, paredes que seguem o contorno.
    N, S = na_porta(GX, GY - GA, FACE), quadro((GX, GY, FACE), (-1, 0, 0), (0, 1, 0))
    esp = 2.0
    N2, S2 = N @ mover(z=0.2 - esp), S @ mover(z=-0.2 - esp)
    p.chapa([(8, 4.4), (53, 0.8), (54.4, 9), (54.4, 18), (18.5, 18), (14, 22.4), (8, 22.4)], [], esp, CASCO, mx=N2)
    p.chapa([(92, 3.0), (104, 4.6), (110, 5.6), (161, 6.2), (220, 1.0), (228, 1.0), (240, 5), (254, 17), (248, 22.4), (92, 22.4)], [], esp, CASCO, mx=N2)
    rasgo = lambda k: [(306.4 - k, 4.4), (316.7 - k, 9.4), (322.4 - k, 15.2), (322.2 - k, 20.0)]
    p.chapa([(254, 17), (280, 3.0), (324, 3.0), (324, 22.4), (288, 22.4), (283, 17)], [rasgo(k) for k in (0, 10.8, 21.6)], esp, CASCO, mx=N2)
    lado = lambda q: [(-x, d) for x, d in q]
    p.chapa(lado([(6, 2.7), (54.6, 2.5), (79, 16.3), (52.3, 17.2), (47, 22.3), (6, 22.3)]), [], esp, CASCO, mx=S2)
    p.chapa(lado([(82, 16.3), (94, 4.6), (104, 1.4), (116, 1.0), (171, 6.2), (222, 5.6), (231, 3.0), (239, 10), (254.7, 17.6), (250, 22.3), (88, 22.3)]), [], esp, CASCO, mx=S2)
    p.chapa(lado([(279, 0.8), (322, 7.4), (322, 22.3), (279, 22.3)]), [], esp, CASCO, mx=S2)
    parede(p, [(6, 0.3, 2.7, 22.3), (-1.2, 5.3, 3.6, 22.3), (-1, 8.5, 3.0, 22.3), (1.5, 20, 1.6, 22.3), (0.5, 50, 0.6, 22.3), (-0.5, 78, 0.6, 22.3), (2, 89, 1.8, 22.3), (-0.5, 100, 2.2, 22.4), (1, 118, 5.0, 22.4), (8, 122.9, 4.6, 22.4)], CASCO)
    parede(p, [(322, 0.4, 7.4, 22.3), (328.7, 6.5, 8.4, 22.3), (332.5, 24.7, 0.6, 22.3), (329, 35, 6.5, 22.3), (331.3, 45.4, 1.8, 22.3), (329.5, 51, 1.9, 22.3), (329.5, 68, 1.9, 20.6), (329.5, 92, 1.9, 20.6), (329.5, 103, 1.9, 22.4), (329.2, 110, 3.2, 22.4), (330.7, 115, 2.2, 22.4), (330.7, 118, 3.0, 22.4), (324, 122.9, 3.0, 22.4)], CASCO)
    # As duas abas da ponta, que se abrem em V e deixam o meio mais fundo.
    X = quadro((GX + 329.4, GY, FACE), (0, 1, 0), (1, 0, 0))
    for q in ([(45.4, 1.9), (51, 2.2), (68.4, 19.6), (65, 22.4), (45.4, 22.4)], [(110, 3.2), (112.5, 2.4), (115, 2.4), (115, 22.4), (98, 22.4), (92.4, 19.6)]):
        p.chapa([(-y, d) for y, d in q], [], 1.6, CASCO, mx=X)
    # O fundo preto brilhante atrás de cada braço, nas duas laterais.
    for M, sinal, l in ((N, 1, [[(52, 3.4), (97, 3.4), (97, 18), (52, 18)], [(234, 3.4), (281, 3.4), (281, 17.4), (252, 17.4), (238, 9)]]), (S, -1, [[(52, 3.4), (95, 3.4), (84, 17), (52, 17)], [(236, 3.4), (281, 3.4), (281, 17.4), (253, 17.4), (238, 9)]])):
        for q in l:
            p.chapa([(sinal * x, d) for x, d in q], [], 1.2, BRILHO, mx=M @ mover(z=-3.2))
    # O aro preto brilhante de cada boca.
    for x, y in BOCAS:
        p.torno([(52.5, -9.5), (52.5, 0.3), (52.1, 0.75), (51.4, 0.75), (50.9, 0.2), (50.7, -4), (51.0, -12), (51.4, -21.6)], BRILHO, mx=quadro((GX + x, GY - y, FACE), (1, 0, 0), (0, 0, -1)), lados=96)


def braco(p, sx, sy):
    """Um braço do X: o fundo preto, três barras acesas em telhado e os frisos altos entre elas, que dobram na lateral."""
    cx, cy = BOCAS[1]
    g = lambda x, y, d: (cx + sx * (cx - x), cy + sy * (y - cy) - (0 if sy > 0 else 0.3), d)
    faceta(p, [g(*q) for q in ((54, 121.4, 3.2), (99, 122.6, 3.2), (133, 101.6, 2.0), (128, 88, 2.0), (117, 80.4, 2.0), (100, 90.8, 2.0), (80, 96, 2.0), (69, 112.3, 3.0))], BRILHO, 3)
    barras = [((70.5, 121.6), (118.5, 88.7)), ((79.0, 121.6), (123.0, 94.0)), ((88.0, 121.6), (127.6, 98.9))]

    def ate_a_boca(a, b, r):
        """Onde a reta de a para b encosta no círculo da ventoinha do meio."""
        d = (b - a).normalized()
        o = a - Vector((cx, cy))
        k = o.dot(d)
        return a + d * (-k - math.sqrt(max(k * k - o.length_squared + r * r, 0)))

    linhas = []
    for (a, b) in barras:
        a, b = Vector(a), Vector(b)
        d = (b - a).normalized()
        n = Vector((-d.y, d.x))
        linhas.append((a, b, d, n))

    def fita(perfil, a, b, n, r, m, t=False):
        """Um perfil (lado, d) levado da borda até a boca, com a ponta dobrada na lateral."""
        trilhas = []
        for w, d in perfil:
            ini = a + n * w
            ini = ini + (b - a) * ((121.8 - ini.y) / (b - a).y)  # todas começam na mesma borda
            fim = ate_a_boca(ini, ini + (b - a), r)
            trilhas.append([(ini.x - 7.2, 122.9, 8.4 + min(d, 0) * 0.3), (ini.x - 0.8, 122.9 - max(d, 0) * 0.3, d + 1.4)] + [(*(ini.lerp(fim, k / 5)), d) for k in range(6)])
        q = len(perfil)
        total = [0.0]
        for i in range(1, 8):
            total.append(total[-1] + (Vector(trilhas[0][i]) - Vector(trilhas[0][i - 1])).length)
        for i in range(7):
            for j in range(q - 1):
                ts = [min(1, (total[-1] - total[k]) / (total[-1] - total[1])) for k in (i, i + 1)] if t else None
                pts = [g(*trilhas[j][i]), g(*trilhas[j][i + 1]), g(*trilhas[j + 1][i + 1]), g(*trilhas[j + 1][i])]
                vs = [gp(*k) for k in pts]
                nn = (vs[1] - vs[0]).cross(vs[2] - vs[0])
                f = (0, 1, 2, 3)
                if (nn.z > 0) if i > 1 else (nn.y * sy > 0):
                    f = f[::-1]
                o = len(p.t)
                p.malha([tuple(v) for v in vs], [f], m)
                if t:
                    p.t[o:o + 4] = [ts[0], ts[1], ts[1], ts[0]]
        # A tampa do lado da ventoinha.
        o = len(p.t)
        pts = [g(*tr[7]) for tr in trilhas] + [g(trilhas[-1][7][0], trilhas[-1][7][1], 3.2), g(trilhas[0][7][0], trilhas[0][7][1], 3.2)]
        quad(p, pts, m, (Vector((cx, cy, 0)) - Vector(pts[0])).normalized())
        if t:
            p.t[o:] = [0.0] * (len(p.t) - o)

    for a, b, d, n in linhas:
        fita([(-1.95, 1.7), (0.5, 0.35), (1.95, 0.9)], a, b, n, 53.9, LUZ_P, True)
    frisos = [(linhas[0], -2.75)] + [(l, 2.75) for l in linhas]
    for (a, b, d, n), w in frisos:
        fita([(w - 0.85, 2.6), (w - 0.6, -0.5), (w + 0.35, -0.8), (w + 0.85, 2.6)], a, b, n, 53.4, FRISO)


def xlr8(p, larg, m, mx, seta=None, esp=0.12):
    """O letreiro XLR8: o X é uma seta (vermelha onde há cor) com dois braços soltos."""
    k = larg
    for i, c in enumerate(([(0, 0.174), (0.043, 0.174), (0.110, 0.087), (0.043, 0), (0, 0), (0.067, 0.087)], [(0.139, 0.174), (0.183, 0.174), (0.126, 0.099), (0.104, 0.128)], [(0.139, 0), (0.183, 0), (0.126, 0.075), (0.104, 0.046)])):
        p.chapa([((x - 0.5) * k, (y - 0.087) * k) for x, y in c], [], esp, (seta or m) if i == 0 else m, mx=mx, so_topo=True)
    for forma in LOGOS["xlr8"]["formas"][3:]:
        cs = [[((x - 0.5) * k, (y - 0.087) * k) for x, y in c] for c in forma]
        p.chapa(cs[0], cs[1:], esp, m, mx=mx, so_topo=True)


def cruz(p, mx, r, m):
    """O rebaixo em cruz de um parafuso."""
    for a in (0, 90):
        p.caixa((0, 0, 0), (r * 1.25, r * 0.26, 0.1), m, 0, giro=mx @ rot(a + 20, "Z"))


def dissipador(p):
    """Os dois blocos de aletas, os tubos de calor e a placa da ponta."""
    fino = mat("lado da aleta", 0.24, 0.34, 0.55)

    def faixa(x0, x1, y0, d0, y1, d1, fora, tubo=None):
        """Uma face de aletas; `tubo` é a altura do cano que aparece no fundo delas."""
        cortes = [0.0, 1.0]
        if tubo and d0 < tubo - 3 and d1 > tubo + 3:
            cortes = [0.0, (tubo - 3 - d0) / (d1 - d0), (tubo + 3 - d0) / (d1 - d0), 1.0]
        for a, b in zip(cortes, cortes[1:]):
            ya, yb, da, db = y0 + (y1 - y0) * a, y0 + (y1 - y0) * b, d0 + (d1 - d0) * a, d0 + (d1 - d0) * b
            no_tubo = len(cortes) > 2 and a > 0 and b < 1
            uv = (lambda x, y, z: (x, z - FACE - tubo)) if no_tubo else (lambda x, y, z: (x, 60 + z - FACE + y))
            quad(p, [(x0, ya, da), (x1, ya, da), (x1, yb, db), (x0, yb, db)], ALETAS, fora, uv=uv)

    def deitada(x0, x1, y0, y1, d, fora, tubos=()):
        marcas = sorted({y0, y1} | {q for t in tubos for q in (t - 3, t + 3) if y0 < q < y1})
        for a, b in zip(marcas, marcas[1:]):
            t = next((t for t in tubos if a >= t - 3.01 and b <= t + 3.01), None)
            uv = (lambda x, y, z, t=t: (x, GY - y - t)) if t is not None else (lambda x, y, z: (x, 60 + y))
            quad(p, [(x0, a, d), (x1, a, d), (x1, b, d), (x0, b, d)], ALETAS, fora, uv=uv)

    def bloco(x0, x1, y0, y1, d1, porta, tubo_porta, tubos=()):
        ch = 3.4
        for y, s, tb in ((y1, 1, tubo_porta), (y0, -1, 32.5)):
            faixa(x0, x1, y, 21.6, y, d1 - 8, (0, s, 0), tb)
            faixa(x0, x1, y, d1 - 8, y - s * ch, d1, (0, s, 0.4))
        deitada(x0, x1, y0, y1, 21.6, (0, 0, -1))
        deitada(x0, x1, y0 + ch, y1 - ch, d1, (0, 0, 1), tubos)
        # As chapas das pontas do bloco, lisas.
        for x, s in ((x0, -1), (x1, 1)):
            quad(p, [(x, y0, 21.6), (x, y1, 21.6), (x, y1, d1 - 8), (x, y1 - ch, d1), (x, y0 + ch, d1), (x, y0, d1 - 8)], fino, (s, 0, 0))

    canos = (13.5, 32, 52, 71.5, 91, 111)
    bloco(9.5, 62.4, 2.6, 121, 57, 121, 32.5)
    bloco(62.4, 123.4, 2.6, 103, 53, 103, 32.5)
    bloco(160.5, 323.4, 2.0, 121.4, 53, 121.4, 32.5, canos)
    # A fileira de baixo do bloco grande, mais estreita, e as três carreiras de travas entre as aletas.
    for y, s in ((9, -1), (114, 1)):
        faixa(184, 306, y, 53, y, 56.2, (0, s, 0))
    escala = 2.1 / 1.83
    for y in (10.7, 61, 105):
        p.caixa((GX + 249, GY - y, FACE + 53.4), (120, 4.6, 1.4), TRAVINHA, 0, uv=lambda x, yy, z: (x * escala, yy))
    p.caixa((GX + 198.5, GY - 61, FACE + 54.6), (14, 8, 2.0), NIQUEL, 0.8)
    p.caixa((GX + 93.4, GY - 2.4, FACE + 46.5), (59, 0.8, 4.4), TRAVINHA, 0, uv=lambda x, y, z: (x * escala, z))
    p.caixa((GX + 93, GY - 103.2, FACE + 46.0), (58, 0.6, 0.9), NIQUEL, 0)
    # Os seis tubos: saem do bloco grande, mergulham no vão do meio até a base do processador gráfico; dois voltam por cima.
    for y in canos:
        d0, yc = 41.0 if y in (32, 91) else 32.5, 47 + (y - 62) * 0.42
        p.tubo([tuple(gp(163, y, d0)), tuple(gp(152, y * 0.96 + yc * 0.04, d0 + 0.4)), tuple(gp(142, (y + yc) / 2, d0 + (47.5 - d0) * 0.45)), tuple(gp(133, yc, 47.0)), tuple(gp(120, yc, 48.6))], 3.0, CALOR, lados=16, passos=7)
    for y, yc in ((38, 40), (96, 62)):
        p.tubo([tuple(gp(120, y, 32.8)), tuple(gp(130, y, 33.2)), tuple(gp(137, (y * 2 + yc) / 3, 38.5)), tuple(gp(132, (y + yc * 2) / 3, 45.4)), tuple(gp(121, yc, 48.4))], 3.0, CALOR, lados=16, passos=7)
    p.caixa((GX + 92, GY - 47, FACE + 54.4), (62, 66, 4), NIQUEL, 0.4)
    # A placa da ponta: escovada, com as pontas redondas dos tubos, o furo-chave de cada um e dois parafusos.
    X = quadro((GX + 323.4, GY, FACE), (0, 1, 0), (1, 0, 0))
    q = [(2.0, 21.8), (2.0, 45), (5.4, 51.6), (76, 51.6), (76, 56.2), (103, 56.2), (103, 53.6), (118.6, 53.6), (121.4, 47.6), (121.4, 21.8)]
    p.chapa([(-y, d) for y, d in q], [], 0.7, NIQUEL_E, mx=X)
    for y in canos:
        d = 41.4 if y in (32, 91) else 32.4
        p.torno([(3.5, 0), (3.5, 0.35), (3.15, 0.35), (3.1, 1.9), (2.7, 2.9), (1.8, 3.7), (0.9, 4.0), (0, 4.05)], CALOR, mx=X @ mover(-y, d, 0.7), lados=28)
        p.cil(tuple((X @ mover(-y, d + 4.1, 0.7)).translation), 1.25, 0.06, POCO, eixo="x", lados=16, chanfro=0)
    for y in (23.8, 98.4):
        p.torno([(2.1, 0), (2.1, 0.5), (1.5, 1.0), (0, 1.1)], NIQUEL, mx=X @ mover(-y, 26.4, 0.7), lados=24)
        cruz(p, X @ mover(-y, 26.4, 1.8), 1.7, POCO)
    # A cantoneira dos três furos, na ponta, e a aba dela deitada.
    c = [(0, 52), (75.6, 52), (75.6, 59.4), (69, 59.4), (67, 60.4), (64, 60.4), (62, 58.6), (40, 58.6), (38.4, 60.2), (34, 60.2), (32, 58.6), (12, 58.6), (10, 59.8), (1.6, 59.8), (0, 58.4)]
    p.chapa([(-y, d) for y, d in c], [circ(-7.5, 56, 1.5, 16), circ(-36, 56, 1.5, 16), circ(-65.4, 56, 1.5, 16)], 0.9, NIQUEL, mx=X @ mover(z=4.0))
    p.chapa(ret(-117, 309, -1, 328, 0.8), [], 0.9, NIQUEL, mx=quadro((GX, GY, FACE + 57.4), (0, 1, 0), (0, 0, 1)) @ Matrix(((1, 0, 0, 0), (0, -1, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1))))
    # Os espaçadores niquelados entre as aletas e a chapa traseira.
    for x, y, d in ((67, 117, 55), (7.6, 117, 55), (71, 5, 54), (160, 5, 54), (183, 115, 54), (314, 113, 58), (314, 9, 58), (163, 116, 54)):
        p.cil(tuple(gp(x, y, d)), 2.1, 62.4 - d, NIQUEL, lados=18)
        p.cil(tuple(gp(x, y, 60.6)), 3.0, 1.4, NIQUEL, lados=6, chanfro=0)
    p.caixa((GX + 36, GY - 111, FACE + 58.2), (66, 21, 1.2), NIQUEL, 0.4)
    # A presilha dos fios, na porta.
    p.caixa((GX + 66.0, GY - 120.4, FACE + 28), (4.4, 1.2, 14), NIQUEL, 0.3)
    p.caixa((GX + 74, GY - 121, FACE + 34.6), (17, 1.0, 2.2), NIQUEL, 0.3)


def circuito(p):
    """A placa de circuito com o encaixe dourado, o que aparece na borda dela e o conector de energia com o plugue."""
    B = quadro((GX, GY, GZ - 6.8), (1, 0, 0), (0, 0, 1))
    q = [(4, 1), (44, 1), (44, -12), (54.8, -12), (54.8, -4.4), (57.2, -4.4), (57.2, -12), (127.4, -12), (127.4, -1), (130.8, -1), (130.8, -10.4), (139.5, -10.4), (143, -6.6), (143, -4.4), (137, -4.4), (137, 1), (165, 1), (168, 4), (168, 118), (154, 118), (154, 96), (117, 96), (113, 118), (4, 118)]
    p.chapa([(x, -y) for x, y in q], [], 1.6, PCB, mx=B, lado=FR4)
    # Os contatos: um por milímetro, dos dois lados.
    for x0, x1 in ((44.6, 54.4), (57.6, 127)):
        for z in (-0.03, 1.63):
            p.caixa(((x0 + x1) / 2 + GX, GY + 8.2, GZ - 6.8 + z), (x1 - x0, 7.0, 0.05), CONTATO, 0, uv=lambda x, y, z: (x * 2.1, y))
    k = lambda x, y, d, l, a, h, m, r=0.3: p.caixa((GX + x, GY - y, FACE + d - h / 2), (l, a, h), m, r)
    P0 = 59.7  # onde os componentes apoiam
    # Do lado do encaixe: a bobina R22, os capacitores e os menores.
    k(42.5, 11, P0, 11, 10, 7.6, BOBINA, 0.6)
    k(30, 10, P0, 5, 8, 3, CHIP)
    for x, y in ((24, 9), (52.5, 9), (131, 8), (139, 13)):
        p.cil(tuple(gp(x, y, P0 - 7)), 3.1, 7, CAPAC, lados=24)
        p.chapa([(0, 0)] + [(2.9 * cos(rad(a)), 2.9 * sin(rad(a))) for a in range(-50, 60, 20)], [], 0.05, mat("marca do capacitor", (0.30, 0.02, 0.16), 0.5), mx=quadro(tuple(gp(x, y, P0 - 7)), (0, 1, 0), (0, 0, -1)), so_topo=True)
    k(94, 8, P0, 34, 9, 2, NIQUEL)
    r = random.Random(12)
    for _ in range(46):
        x, y = r.choice(((r.uniform(8, 125), r.uniform(2.4, 6)), (r.uniform(126, 164), r.uniform(4, 92))))
        k(x, y, P0, *r.choice(((1.8, 1.0, 0.8), (1.0, 1.8, 0.8), (2.6, 2.6, 0.9))), r.choice((CERAMICA, RESISTOR, CHIP, ESTANHO)), 0)
    # Do lado da porta: os conectores das ventoinhas e das luzes, com os fios que sobem para o casco.
    for x, l, m in ((92.5, 9.4, ENCAIXE), (82.6, 9.4, ENCAIXE), (102.4, 6.6, mat("conector vermelho", (0.45, 0.012, 0.016), 0.45)), (109.8, 6.6, ENCAIXE)):
        k(x, 114.6, P0, l, 7, 7.2, m, 0.4)
        for i in range(2 if l < 8 else 1):
            k(x - 1.4 + i * 2.8 if l < 8 else x, 118.0, P0 - 2.4, 1.1, 0.3, 2.6, POCO, 0)
    for pts, rr, m in (([(71, 119, 17), (72.5, 120.6, 27), (75, 120.4, 36), (81, 118.6, 46), (89, 115.6, 52.6)], 2.0, CABO), ([(74, 118, 17), (76, 119.6, 28), (79.5, 119.6, 38), (86, 118, 47), (97, 115.6, 53)], 1.5, CABO),
                       ([(89, 115.6, 52.6), (94, 117.4, 50.8), (101, 116.8, 50.6), (108, 115, 53)], 0.8, CABO), ([(88, 115.6, 52), (93, 118.2, 49.6), (99, 117.4, 50.6), (102, 115, 53)], 0.5, mat("fio amarelo", (0.60, 0.42, 0.03), 0.5)), ([(88, 116.4, 52), (92, 118.6, 50.4), (98, 118.2, 51.6), (103, 115.4, 53)], 0.5, mat("fio azul", (0.03, 0.13, 0.50), 0.5))):
        p.tubo([tuple(gp(*q)) for q in pts], rr, m, lados=10, passos=6)
    # A energia: o conector de 16 pinos na placa e o plugue encaixado nele, no recorte da chapa traseira.
    p.caixa((GX + 138.2, GY - 89.5, GZ - 14), (22.4, 13, 9.6), ENCAIXE, 0.6)
    p.caixa((GX + 138.2, GY - 103.5, GZ - 14), (20.6, 17, 8.2), ENCAIXE, 0.8)
    for i in range(6):
        p.caixa((GX + 138.2 - 8.0 + i * 3.2, GY - 105.5, GZ - 9.7), (2.4, 9, 0.5), PLAST2, 0.2)
    p.caixa((GX + 138.2, GY - 99, GZ - 8.9), (6.4, 11, 1.4), ENCAIXE, 0.4)


def espelho_traseiro(p):
    """A chapa traseira escovada: o vazado com a seta, os letreiros, os riscos, a cruz do processador gráfico e os parafusos."""
    T = GZ - 1.4
    E = quadro((GX, GY, T), (1, 0, 0), (0, 0, 1))  # y local volta para a placa-mãe; a porta fica em y negativo
    c = lambda X, Y: (133.2 - X / 13.55, -84.87 + Y / 13.55)  # do recorte da foto para a placa
    f = lambda px, py: ((1812 - px) / 5.42, (py - 670) / 5.42)  # da foto inteira
    vazado = [(187.3, -107.6), (195, -115.4), (302.6, -115.4), (310.8, -107.6), (310.8, -13.7), (302.6, -6), (195, -6), (187.3, -13.7)]
    xis = arredonda([c(*q) for q in ((52, 48), (240, 46), (348, 156), (908, 156), (1030, 48), (1200, 46), (1214, 92), (986, 320), (988, 728), (1216, 950), (1208, 984), (1035, 984), (905, 876), (345, 876), (236, 985), (60, 985), (58, 940), (276, 725), (276, 325), (56, 85))], 1.2, 3)
    dentes = [[(x + 4.1 * cos(rad(a)), -4.1 + 4.1 * sin(rad(a))) for a in range(180, 361, 20)] + [(x + 4.1, -1.2), (x - 4.1, -1.2)] for x in (70.6, 14.5)]
    orelha = [(0, -86), (6, -86), (9.4, -87.6), (10.6, -91), (9.4, -94.4), (6, -96), (0, -96)]
    fora = [(0, -0.4), (136, -0.4), (137.5, -4.6), (150, -4.6), (168.6, -1.6), (168.6, -0.4), (330.6, -0.4), (331, -1), (331, -120.4), (330.4, -121), (153.4, -121), (153.4, -95.2), (113, -95.2), (113, -121), (0, -121)] + orelha[::-1]
    p.chapa(fora, [vazado, xis] + dentes, 1.4, ESPELHO, mx=E)
    # As bordas dobradas para baixo.
    for x0, x1, y in ((0, 113, -120.5), (153.4, 331, -120.5), (0, 136, -0.9), (168.6, 331, -0.9)):
        p.caixa((GX + (x0 + x1) / 2, GY + y, T - 1.4), (x1 - x0, 1.0, 3.6), CASCO, 0.3)
    for x, y0, y1 in ((330.4, -120, -1), (113.4, -121, -96), (153, -121, -96)):
        p.caixa((GX + x, GY + (y0 + y1) / 2, T - 1.4), (1.0, y1 - y0, 3.6), CASCO, 0.3)
    p.caixa((GX + 133.2, GY - 95.6, T - 1.4), (40, 1.0, 3.6), CASCO, 0.3)
    # A seta larga por cima do vazado, com o filete branco, e a borda clara do corte.
    seta = [f(*q) for q in ((473, 46), (737, 46), (412, 340), (737, 635), (472, 635), (148, 340))]
    p.chapa(seta, [], 1.1, ESPELHO, mx=E @ mover(z=0.25))
    p.chapa(encolhe(seta, 0.25), [encolhe(seta, 1.15)], 0.05, BRANCO, mx=E @ mover(z=1.4), so_topo=True)
    # Os riscos brancos.
    alto = E @ mover(z=1.4)
    for q in ([(1631, 20), (1641, 20), (1560, 101), (1553, 108), (1520, 141), (1513, 141), (1546, 108)], [(1556, 102), (1601, 102), (1599, 108), (1550, 108)], [(1590, 108), (1599, 108), (1445, 262), (1441, 266), (1441, 254)],
              [(1198, 470), (1198, 482), (1041, 644), (1026, 644)], [(1104, 540), (1104, 548), (1008, 644), (1001, 644)], [(1129, 611), (1138, 611), (1095, 655), (1072, 655), (1072, 649), (1092, 649)]):
        p.chapa([f(*k) for k in q], [], 0.04, BRANCO, mx=alto, so_topo=True)
    # Os letreiros.
    p.marca("pny", 47.4, BRANCO, alto @ mover(26.4, -30.1), esp=0.05)
    xlr8(p, 50, BRANCO, alto @ mover(27.95, -53.6), VERMELHO, esp=0.05)
    for i, l in enumerate("GAMING"):
        p.texto(l, 2.9, BRANCO, alto @ mover(4.4 + i * 9.45, -64.6), esp=0.05, fonte="bahnschrift.ttf")
    p.marca("geforce", 97, BRANCO, alto @ mover(171, -60.6) @ rot(90, "Z"), esp=0.05)
    for x, y, a in ((51.6, -31, 0), (55.8, -50.6, 0), (167.0, -10.6, 90)):
        p.texto("®", 1.7, BRANCO, alto @ mover(x, y) @ rot(a, "Z"), esp=0.05)
    # A faixa dos selos, um tico torta como a original.
    F = alto @ mover(44.6, -2.9) @ rot(1.6, "Z")
    p.chapa(arredonda(ret(-20.6, -2.2, 20.6, 2.2), 0.7, 3), [], 0.03, mat("faixa dos selos", 0.075, 0.55), mx=F, so_topo=True)
    x = -18.6
    for s in ("CE", "FC", "KC", "VCCI", "UKCA", "HF", "RoHS"):
        p.texto(s, 1.7, CINZA, F @ mover(x + 0.5 * len(s), 0, 0.03), esp=0.03)
        x += 1.9 + len(s) * 1.22
    # Os parafusos: a arruela recartilhada e a cabeça niquelada.
    for px, py in ((96, 61), (828, 86), (948, 170), (1460, 53), (1427, 162), (1768, 53), (828, 369), (948, 646), (92, 637)):
        M = alto @ mover(*f(px, py))
        p.torno([(3.5, 0), (3.5, 0.35), (3.1, 0.6), (2.5, 0.6), (2.4, 0.3)], PLAST2, mx=M, lados=24, liso=False)
        p.torno([(2.4, 0.2), (2.35, 0.75), (1.9, 1.0), (0, 1.0)], NIQUEL, mx=M, lados=24)
        cruz(p, M @ mover(z=1.02), 1.9, POCO)
    for x, y in ((70.6, -4.1), (14.5, -4.1), (5.4, -91)):
        M = E @ mover(x, y)
        p.chapa(circ(0, 0, 5.2, 24), [], 0.4, CASCO, mx=M @ mover(z=-1.2))
        p.torno([(2.5, -0.8), (2.45, 0.1), (2.0, 0.4), (0, 0.4)], NIQUEL, mx=M, lados=24)
        cruz(p, M @ mover(z=0.42), 1.9, POCO)
    # A cruz do processador gráfico: chapa cromada com um cordão em relevo em volta da janela.
    G = E @ mover(z=0.1)
    cromo = mat("cromo da cruz", 0.56, 0.13, 1.0)
    fora = [(222, 103), (262, 150), (330, 206), (400, 215), (455, 205), (520, 186), (760, 186), (825, 205), (880, 216), (950, 202), (1020, 140), (1060, 88), (1146, 128), (1095, 185), (985, 290), (970, 320), (968, 600), (976, 722), (1022, 780), (1148, 890), (1068, 962), (990, 890), (920, 832), (850, 822), (750, 852), (530, 852), (440, 829), (370, 832), (300, 880), (222, 958), (138, 888), (240, 790), (292, 742), (305, 720), (305, 320), (285, 265), (215, 200), (133, 142)]
    janela = [(500, 296), (690, 284), (742, 305), (830, 305), (850, 338), (850, 420), (868, 470), (868, 570), (850, 612), (850, 715), (820, 733), (755, 733), (695, 750), (580, 750), (520, 733), (440, 733), (422, 710), (422, 620), (402, 570), (402, 470), (422, 420), (422, 336), (442, 305)]
    p.chapa(arredonda([c(*q) for q in fora], 1.6, 3), [[c(*q) for q in janela]], 1.0, cromo, mx=G)
    cordao = arredonda([c(*q) for q in ((548, 216), (722, 216), (926, 428), (926, 602), (722, 812), (548, 812), (342, 602), (342, 428))], 3, 4)
    n = len(cordao)
    aneis = [(encolhe(cordao, 0.75 * s), z) for s, z in ((0, 0), (0.55, 0.42), (1.3, 0.42), (1.9, 0))]
    p.malha([(x, y, 1.0 + z) for l, z in aneis for x, y in l], [(a * n + i, a * n + (i + 1) % n, (a + 1) * n + (i + 1) % n, (a + 1) * n + i) for a in range(3) for i in range(n)], cromo, mx=G, liso=True)
    for X, Y in ((175, 118), (1100, 112), (180, 920), (1103, 913)):
        M = G @ mover(*c(X, Y))
        p.torno([(3.55, 0), (3.55, 0.9), (3.2, 1.5), (2.9, 1.5), (2.75, 1.9), (2.3, 2.2), (0, 2.2)], cromo, mx=M, lados=28)
        cruz(p, M @ mover(z=2.22), 1.9, POCO)
    # Atrás da janela: as três bobinas com o número gravado, os capacitores claros e a miudeza em fileiras.
    C0 = quadro((GX, GY, GZ - 5.2), (1, 0, 0), (0, 0, 1))
    def solda(X, Y, l, a, h, m, r=0.0):
        p.caixa((0, 0, 0), (l, a, h), m, r, giro=C0 @ mover(*c(X, Y), h / 2))
    creme, corpo = mat("capacitor creme", (0.42, 0.33, 0.22), 0.5), mat("bobina da janela", 0.030, 0.45)
    for X, Y in ((538, 445), (538, 587), (735, 515)):
        solda(X, Y, 5.4, 9.2, 0.7, ESTANHO)
        solda(X, Y, 4.9, 7.6, 2.6, corpo, 0.2)
        for i, s in enumerate(("220", "2R0", "050")):
            p.texto(s, 1.25, CINZA, C0 @ mover(*c(X, Y - 14 + i * 22), 2.62) @ rot(180, "Z"), esp=0.03, fonte="bahnschrift.ttf")
    for Y in (405, 475, 540, 615):
        for s in (-1, 1):
            solda(612 + s * 20, Y, 2.0, 3.0, 1.3, creme, 0.1)
        solda(612, Y, 1.0, 1.2, 1.4, ESTANHO)
    r = random.Random(4)
    cheio = [(500, 385, 578, 640), (570, 380, 655, 640), (700, 460, 772, 570)]
    for i in range(17):
        for j in range(17):
            X, Y = 460 + i * 21.5, 340 + j * 21.2
            if any(a - 6 < X < c_ + 6 and b - 6 < Y < d + 6 for a, b, c_, d in cheio) or r.random() < 0.26:
                continue
            solda(X + r.uniform(-3, 3), Y, *((1.0, 0.55) if r.random() < 0.5 else (0.55, 1.0)), 0.55, r.choice((creme, creme, CERAMICA, ESTANHO)))
    for X0, Y0, X1, Y1, q in ((350, 172, 905, 172, 17), (350, 864, 905, 864, 17), (290, 340, 290, 710, 11), (978, 340, 978, 710, 11), (120, 60, 330, 175, 9), (1010, 110, 1180, 60, 7), (100, 960, 270, 800, 8), (1000, 820, 1170, 960, 8)):
        for i in range(q):
            k = (i + r.uniform(0.2, 0.8)) / q
            solda(X0 + (X1 - X0) * k, Y0 + (Y1 - Y0) * k, *((1.5, 0.8) if X1 != X0 else (0.8, 1.5)), 0.7, r.choice((creme, ESTANHO, CERAMICA)))


def saidas(p):
    """A chapa das saídas de vídeo: furos em triângulo, três DisplayPort, um HDMI, o rasgo comprido e as linguetas que entram no gabinete."""
    K = atras(-230.15, 0, 0)  # rente às tampas das baias: a borda da chapa fica por baixo da do gabinete
    chapa = mat("chapa da placa", 0.33, 0.36, 0.45)
    q = lambda px, py: ((760 - px) / 4.82 - 97, GZ - (556 - py) / 4.82)
    furos = []
    for i in range(9):
        for j in range(18):
            px, py = 243.5 + j * 22.05, 292.6 + i * 19.35
            if (j == 16 and i in (3, 4, 7, 8)) or (j == 17 and i in (4, 8)):
                continue
            s = -1 if (i + j) % 2 == 0 else 1
            furos.append([q(px + s * 7.2, py), q(px - s * 5.8, py + 7.6), q(px - s * 5.8, py - 7.6)])
    dps = [[(q(*k)[0] - 0.9, q(*k)[1]) for k in ((o - 1, 497.5), (o + 86.5, 497.5), (o + 86.5, 527.5), (o + 10, 527.5), (o - 1, 517))] for o in (212.5, 314, 415.5)]
    hdmi = [(q(*k)[0] - 0.9, q(*k)[1]) for k in ((526, 497), (603, 497), (603, 516), (597, 519), (590, 528.5), (541, 528.5), (533, 519), (526, 516))]
    # O contorno é o das três tampas que ela substitui: mesma largura, de cima da segunda baia até embaixo da quarta.
    p.chapa(ret(TAMPA_X[0], BAIA - 3 * 20.32 - TAMPA_Z, TAMPA_X[1], BAIA - 20.32 + TAMPA_Z), furos + dps + [hdmi], 1.0, chapa, mx=K)
    for l in dps + [hdmi]:
        p.chapa(encolhe(l, -0.35), [l], 0.12, NIQUEL, mx=K @ mover(z=1.0))
    p.texto("HDMI", 1.9, mat("gravado na chapa", 0.10, 0.5), K @ mover(*q(622, 512), 1.02) @ rot(90, "Z"), esp=0.02)
    # O rasgo comprido é um vinco para dentro.
    v = ret(-74.4, 181.6, -70.0, 215.4, 2.1, 6)
    p.chapa(v, [encolhe(v, 0.7)], 0.3, chapa, mx=K @ mover(z=1.0))
    p.chapa(encolhe(v, 0.7), [], 0.02, ALU, mx=K @ mover(z=1.0), so_topo=True)
    # As linguetas passam por dentro do gabinete, atrás da chapa dele.
    base = [(-75.8, 173.9), (-75.8, 232.0), q(706, 542), q(726, 522), q(754, 522), q(759, 517), q(759, 480), q(753, 474), q(726, 474), q(705, 452), q(705, 446), q(726, 424), q(754, 424), q(759, 419), q(759, 382), q(753, 376), q(726, 376), q(705, 355), q(705, 349), q(726, 327), q(754, 327), q(759, 322), q(759, 284), q(753, 278), q(726, 278), q(708, 262)]
    p.chapa(base, [], 0.6, chapa, mx=K @ mover(z=-1.5))
    # A dobra de cima, que o parafuso do gabinete prende.
    p.caixa((-228.4, -27.4, 203.2), (4.4, 1.0, 56), chapa, 0.3)
    escura = mat("lingua das saidas", 0.040, 0.42)
    for d, (a, b, c_, e, g_) in enumerate(dps):
        l = [a, b, c_, e, g_]
        p.chapa(l, [encolhe(l, 0.55)], 8.6, mat("caixa das saidas", 0.10, 0.36, 0.9), mx=K @ mover(z=-7.4))
        p.chapa(l, [], 0.2, POCO, mx=K @ mover(z=-7.4), so_topo=True)
        cx, cz = (a[0] + b[0]) / 2, (a[1] + c_[1]) / 2
        p.caixa((0, 0, 0), (12.0, 1.6, 5.4), escura, 0.15, giro=K @ mover(cx - 0.4, cz + 0.2, -3.6))
        for i in range(10):
            p.caixa((0, 0, 0), (0.45, 0.14, 4.6), CONTATO, 0, giro=K @ mover(cx - 5.2 + i * 1.07, cz + 1.05, -3.6))
    p.chapa(hdmi, [encolhe(hdmi, 0.55)], 8.6, mat("caixa das saidas", 0.10, 0.36, 0.9), mx=K @ mover(z=-7.4))
    p.chapa(hdmi, [], 0.2, POCO, mx=K @ mover(z=-7.4), so_topo=True)
    cx, cz = sum(k[0] for k in hdmi[:2]) / 2, sum(k[1] for k in (hdmi[0], hdmi[4])) / 2
    p.caixa((0, 0, 0), (10.6, 1.3, 5.4), escura, 0.15, giro=K @ mover(cx, cz - 0.3, -3.6))
    for i in range(10):
        p.caixa((0, 0, 0), (0.42, 0.14, 4.6), CONTATO, 0, giro=K @ mover(cx - 4.5 + i, cz + 0.42, -3.6))
    for px, py in ((208, 364), (208, 447), (603, 364), (603, 447)):
        M = K @ mover(*q(px, py), 1.0)
        p.torno([(2.3, 0), (2.3, 0.35), (1.9, 0.7), (0, 0.85)], PLAST2, mx=M, lados=24)
        cruz(p, M @ mover(z=0.86), 1.6, NIQUEL)


def placa_video():
    p = Peca("placa de video", grade=11)
    casco(p)
    for sx in (-1, 1):
        for sy in (-1, 1):
            braco(p, sx, sy)
    # O letreiro aceso da porta: a placa em seis lados, com a borda inclinada, o filete e as letras.
    N = na_porta(GX, GY - GA - 0.2, FACE)
    fora = [(73.6, 24.2), (95, 7.4), (150, 7.4), (162.6, 22), (150.6, 31.2), (82.6, 31.2)]
    dentro = [(79.0, 22.8), (96.0, 9.4), (149.2, 9.4), (160.0, 21.8), (150.2, 29.1), (85.0, 29.1)]
    p.chapa(fora, [], 0.9, CASCO, mx=N)
    p.malha([(x, y, 0.9) for x, y in fora] + [(x, y, 2.2) for x, y in dentro], [(i, (i + 1) % 6, 6 + (i + 1) % 6, 6 + i) for i in range(6)], CASCO, mx=N)
    p.chapa(dentro, [], 0.05, PLAST2, mx=N @ mover(z=2.16), so_topo=True)
    aceso = lambda x: 1 - 0.5 * min(max((x - 79) / 81, 0), 1)
    p.chapa(encolhe(dentro, 0.35), [encolhe(dentro, 1.45)], 0.3, LUZ_P, mx=N @ mover(z=2.15), t=lambda x, y, z: aceso(x))
    antes = len(p.t)
    xlr8(p, 47, LUZ_P, N @ mover(120.5, 19.6, 2.2))
    for i in range(antes, len(p.t)):
        p.t[i] = aceso(p.v[i].x - GX)
    p.marca("geforce", 80, BRANCO, N @ mover(200.8, 13.6, 0.42), esp=0.04)
    p.texto("®", 1.5, BRANCO, N @ mover(242.2, 17.2, 0.42), esp=0.04)
    dissipador(p)
    circuito(p)
    espelho_traseiro(p)
    saidas(p)
    return p


def rotor_placa(nome, mx):
    """Ventoinha da placa de vídeo: sete pás largas, o aro e o adesivo com a seta e o XLR8."""
    p = Peca(nome, mx)
    pa = mat("pa da placa", 0.020, 0.34)
    pas(p, pa, 7, 15.5, 49.6, -70, 52, 45, -9.5, 11, 1.4, curva=1.15)
    p.torno([(17.0, -18), (17.0, -3.0), (16.7, -1.7), (16.0, -0.9), (15.5, -0.85), (15.35, -1.05)], pa, lados=56)
    p.torno([(15.4, -1.05), (0, -1.05)], BRILHO, lados=56)
    p.torno([(49.2, -15), (50.0, -15), (50.0, -4), (49.2, -4)][::-1], pa, lados=72, fecha=True)
    p.chapa([(-7.4, 10.3), (-0.5, 10.3), (7.8, 2.8), (0.5, 2.8)], [], 0.1, VERMELHO, mx=mover(z=-1.03), so_topo=True)
    p.chapa([(0.5, 2.8), (7.8, 2.8), (-0.5, -4.8), (-7.4, -4.8)], [], 0.1, VERMELHO2, mx=mover(z=-1.03), so_topo=True)
    xlr8(p, 16.2, BRANCO, mover(0.5, -8.3, -1.03), VERMELHO)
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
