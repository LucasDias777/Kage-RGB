# Ferramentas para montar o computador no Blender. Tudo em milímetros:
#   x da traseira (-) para a frente (+), y da porta de vidro (-) para a tampa lateral (+), z para cima, com o fundo do gabinete em 0.
import json
import math
import pathlib
import random

import bmesh
import bpy
from mathutils import Matrix, Vector
from mathutils.geometry import delaunay_2d_cdt, tessellate_polygon

AQUI = pathlib.Path(__file__).parent
LOGOS = json.loads((AQUI / "logos.json").read_text())
PI, TAU, sin, cos, rad = math.pi, math.tau, math.sin, math.cos, math.radians
random.seed(5)

# Materiais: cor linear, rugosidade, metal, padrão desenhado no programa (furos, aletas, malha) e a luz que ele emite.
MATS = {}


def mat(nome, cor, rug=0.5, metal=0.0, padrao=0, luz=None, forca=1.0, vidro=0.0, verniz=0.0):
    if nome not in MATS:
        c = (cor,) * 3 if isinstance(cor, (int, float)) else tuple(cor)
        MATS[nome] = dict(cor=c, rug=rug, metal=metal, padrao=padrao, luz=luz, forca=forca, vidro=vidro, verniz=verniz, i=len(MATS))
    return nome


# Os padrões que o programa sabe desenhar por ponto (o número vai no arquivo).
LISO, FURO_HEX, TELA, ALETA, TRANCA, ESCOVADO, SERPENTINA, FURO_TRI, FURO_FINO = range(9)
FURO_PINO = 10  # um furo por milímetro, nos dois sentidos (o 9 é o piso)
POLIDO = 12  # metal polido e redondo, com os riscos claros das luzes em volta
ESCOVA_FINA = 13  # alumínio escovado de verdade: os riscos correm em u e entortam o reflexo
JATEADO = 14  # metal ou plástico de grão fino, em u e v
LAMINA = 11  # as aletas da placa de vídeo: u corre de uma para a outra e, de -3 a 3, v é a altura no cano que passa atrás delas

ACO = mat("aco preto", 0.020, 0.52)
ACO2 = mat("aco interno", 0.016, 0.60)
PLAST = mat("plastico preto", 0.017, 0.46)
PLAST2 = mat("plastico escuro", 0.010, 0.38)
BRILHO = mat("plastico brilhante", 0.008, 0.12, verniz=1.0)
BORRACHA = mat("borracha", 0.008, 0.85)
TELA_F = mat("tela fina", 0.012, 0.6, padrao=TELA)
HEX = mat("chapa furada", 0.018, 0.55, padrao=FURO_HEX)
FINO = mat("chapa de furo fino", 0.018, 0.55, padrao=FURO_FINO)
PRATA = mat("prata", 0.62, 0.28, 1.0)
ACO_CLARO = mat("aco claro", 0.42, 0.38, 1.0)
ALU = mat("aluminio escuro", 0.060, 0.40, 0.9)
OURO = mat("ouro", (0.70, 0.46, 0.16), 0.30, 1.0)
BRANCO = mat("tinta branca", 0.62, 0.55)
CINZA = mat("tinta cinza", 0.20, 0.55)
COBRE = mat("cobre", (0.60, 0.26, 0.14), 0.28, 1.0)


class Peca:
    """Um componente: junta as malhas dele, cada face com o seu material e cada canto com o desenho e a posição na luz."""

    todas = {}

    def __init__(self, nome, base=None, grade=None):
        """grade: de quantos em quantos mm as chapas grandes ganham pontos por dentro, para a luz assada sair lisa."""
        self.nome, self.m, self.grade = nome, base or Matrix.Identity(4), grade
        self.v, self.f, self.fm, self.fs, self.uv, self.t = [], [], [], [], [], []
        Peca.todas[nome] = self

    def malha(self, verts, faces, m, liso=False, uv=None, t=None, mx=None):
        """uv: função (x, y, z local) -> (u, v) em mm; t: função -> 0 a 1, a posição do ponto na fila de LEDs."""
        n = len(self.v)
        mx = self.m @ mx if mx else self.m
        faces = para_fora(verts, faces)
        for p in verts:
            self.v.append(mx @ Vector(p))
            self.uv.append(uv(*p) if uv else None)
            self.t.append(t(*p) if callable(t) else (t or 0.0))
        vira = mx.to_3x3().determinant() < 0
        for f in faces:
            f = [n + i for i in f]
            self.f.append(f[::-1] if vira else f)
            self.fm.append(m)
            self.fs.append(liso)

    # ---- formas ----
    def caixa(self, c, tam, m, r=0.6, giro=None, **k):
        """Centro e tamanho; r é o chanfro das arestas."""
        w, d, h = (max(s, 0.02) / 2 for s in tam)
        r = min(r, w * 0.48, d * 0.48, h * 0.48)
        mx = Matrix.Translation(c) @ (giro or Matrix.Identity(4))
        if r <= 0.05:
            vs = [(sx * w, sy * d, sz * h) for sz in (-1, 1) for sy in (-1, 1) for sx in (-1, 1)]
            fs = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)]
            return self.malha(vs, fs, m, mx=mx, **k)
        vs, ix = [], {}
        for sz in (-1, 1):
            for sy in (-1, 1):
                for sx in (-1, 1):
                    for e in range(3):
                        p = [w - r, d - r, h - r]
                        p[e] += r
                        ix[sx, sy, sz, e] = len(vs)
                        vs.append((sx * p[0], sy * p[1], sz * p[2]))
        fs = []

        def face(q, n):
            a, b, c3 = (Vector(vs[i]) for i in q[:3])
            fs.append(q if (b - a).cross(c3 - a).dot(Vector(n)) > 0 else q[::-1])

        for e in range(3):
            o = [i for i in range(3) if i != e]
            for s in (-1, 1):
                def canto(a, b):
                    q = [0, 0, 0]
                    q[e], q[o[0]], q[o[1]] = s, a, b
                    return ix[(*q, e)]
                n = [0, 0, 0]
                n[e] = s
                face([canto(-1, -1), canto(1, -1), canto(1, 1), canto(-1, 1)], n)
            # as arestas ao longo do eixo e
            for a in (-1, 1):
                for b in (-1, 1):
                    def ponta(s, eixo):
                        q = [0, 0, 0]
                        q[e], q[o[0]], q[o[1]] = s, a, b
                        return ix[(*q, eixo)]
                    n = [0, 0, 0]
                    n[o[0]], n[o[1]] = a, b
                    face([ponta(-1, o[0]), ponta(1, o[0]), ponta(1, o[1]), ponta(-1, o[1])], n)
        for sx in (-1, 1):
            for sy in (-1, 1):
                for sz in (-1, 1):
                    face([ix[sx, sy, sz, e] for e in range(3)], (sx, sy, sz))
        self.malha(vs, fs, m, mx=mx, **k)

    def torno(self, perfil, m, mx=None, lados=48, liso=True, fecha=False, a0=0.0, a1=TAU, **k):
        """Gira um perfil (raio, altura) em volta de z."""
        volta = abs(a1 - a0 - TAU) < 1e-6
        n = lados if volta else lados + 1
        vs = [(r * cos(a0 + (a1 - a0) * i / lados), r * sin(a0 + (a1 - a0) * i / lados), z) for i in range(n) for r, z in perfil]
        q, fs = len(perfil), []
        for i in range(lados):
            j = (i + 1) % n
            for p in range(q if fecha else q - 1):
                s = (p + 1) % q
                f = [i * q + p, j * q + p, j * q + s, i * q + s]
                if perfil[p][0] < 1e-6:
                    f = [f[0], f[2], f[3]]
                elif perfil[s][0] < 1e-6:
                    f = [f[0], f[1], f[2]]
                fs.append(f)
        if not volta and fecha:
            fs += [list(range(q))[::-1], [(n - 1) * q + p for p in range(q)]]
        self.malha(vs, fs, m, liso=liso, mx=mx, **k)

    def cil(self, c, r, h, m, eixo="z", lados=32, chanfro=0.4, liso=False, **k):
        """c é o centro da base."""
        ch = min(chanfro, r * 0.4, h * 0.4)
        giro = {"z": Matrix.Identity(4), "x": Matrix.Rotation(PI / 2, 4, "Y"), "y": Matrix.Rotation(-PI / 2, 4, "X"), "-x": Matrix.Rotation(-PI / 2, 4, "Y"), "-y": Matrix.Rotation(PI / 2, 4, "X"), "-z": Matrix.Rotation(PI, 4, "X")}[eixo]
        p = [(0, 0), (r - ch, 0), (r, ch), (r, h - ch), (r - ch, h), (0, h)] if ch > 0.02 else [(0, 0), (r, 0), (r, h), (0, h)]
        self.torno(p, m, mx=Matrix.Translation(c) @ giro, lados=lados, liso=liso, **k)

    def chapa(self, fora, furos, esp, m, mx=None, lado=None, liso=False, so_topo=False, **k):
        """Contorno no plano xy, com furos, engrossado em z de 0 a esp."""
        laços = [limpa(fora, 1)] + [limpa(f, -1) for f in furos]
        pts = [p for l in laços for p in l]
        largo = max(max(p[i] for p in pts) - min(p[i] for p in pts) for i in (0, 1))
        if self.grade and largo > self.grade * 1.6:
            try:
                laços, pts, tri = malha_regular(laços, self.grade)
            except KeyError:
                # Contornos que se cruzam: vale a malha simples, e o aviso para acertar o desenho.
                print("line 0: contorno cruzado em", self.nome, [tuple(round(v, 1) for v in l[0]) for l in laços][:3])
                tri = tessellate_polygon([[Vector((x, y, 0)) for x, y in l] for l in laços])
        else:
            tri = tessellate_polygon([[Vector((x, y, 0)) for x, y in l] for l in laços])
        n = len(pts)
        cima = []
        for a, b, c in tri:
            A, B, C = pts[a], pts[b], pts[c]
            s = (B[0] - A[0]) * (C[1] - A[1]) - (B[1] - A[1]) * (C[0] - A[0])
            if abs(s) > 1e-9:
                cima.append((a, b, c) if s > 0 else (a, c, b))
        vt = [(x, y, esp) for x, y in pts]
        self.malha(vt, cima, m, mx=mx, liso=False, **k)
        if so_topo:
            return
        self.malha([(x, y, 0) for x, y in pts], [f[::-1] for f in cima], m, mx=mx, **k)
        vs, fs, o = [], [], 0
        for l in laços:
            q = len(l)
            vs += [(x, y, 0) for x, y in l] + [(x, y, esp) for x, y in l]
            fs += [(o + i, o + (i + 1) % q, o + q + (i + 1) % q, o + q + i) for i in range(q)]
            o += 2 * q
        self.malha(vs, fs, lado or m, mx=mx, liso=liso, **k)

    def tubo(self, pts, r, m, lados=10, passos=10, uvs=True, t=None):
        """Tubo que passa macio pelos pontos."""
        P = [Vector(p) for p in pts]
        fila = []
        for i in range(len(P) - 1):
            a, b = P[i], P[i + 1]
            ta = (P[i + 1] - P[i - 1]) / 2 if i else (P[1] - P[0])
            tb = (P[i + 2] - P[i]) / 2 if i + 2 < len(P) else (P[-1] - P[-2])
            for j in range(passos + (i == len(P) - 2)):
                k = j / passos
                fila.append(a * (2 * k**3 - 3 * k**2 + 1) + ta * (k**3 - 2 * k**2 + k) + b * (-2 * k**3 + 3 * k**2) + tb * (k**3 - k**2))
        d = [(fila[min(i + 1, len(fila) - 1)] - fila[max(i - 1, 0)]).normalized() for i in range(len(fila))]
        n = d[0].orthogonal().normalized()
        vs, comp, uv, q = [], 0.0, [], lados + 1
        for i, (p, e) in enumerate(zip(fila, d)):
            n = (n - e * n.dot(e)).normalized()
            b = e.cross(n)
            comp += (p - fila[i - 1]).length if i else 0
            for j in range(q):
                a = TAU * j / lados
                vs.append(p + (n * cos(a) + b * sin(a)) * r)
                uv.append((comp, a * r))
        fs = [(i * q + j, i * q + j + 1, (i + 1) * q + j + 1, (i + 1) * q + j) for i in range(len(fila) - 1) for j in range(lados)]
        antes = len(self.uv)
        self.malha([tuple(v) for v in vs], fs, m, liso=True, t=t)
        self.uv[antes:] = uv
        for ponta, dobra in ((0, -1), ((len(fila) - 1) * q, 1)):
            self.malha([tuple(v) for v in vs[ponta:ponta + lados]], [list(range(lados))[::dobra]], m)

    def marca(self, nome, larg, m, mx, esp=0.12, centro=True):
        """Um logotipo ou letreiro, como chapinha fina pousada no plano xy."""
        l = LOGOS[nome]
        dx, dy = (0.5, l["alto"] / 2) if centro else (0, 0)
        for forma in l["formas"]:
            cs = [[((x - dx) * larg, (y - dy) * larg) for x, y in c] for c in forma]
            self.chapa(cs[0], cs[1:], esp, m, mx=mx, so_topo=True)

    def texto(self, s, alt, m, mx, fonte="segoeuib.ttf", esp=0.1, centro=True, esticado=1.0, inclina=0.0):
        c = bpy.data.curves.new("t", "FONT")
        c.body, c.size, c.shear, c.space_character = s, alt * 1.38, inclina, esticado
        c.font = bpy.data.fonts.load(f"C:/Windows/Fonts/{fonte}", check_existing=True)
        c.align_x, c.align_y = ("CENTER", "CENTER") if centro else ("LEFT", "BOTTOM_BASELINE")
        c.resolution_u = 3
        o = bpy.data.objects.new("t", c)
        me = o.to_mesh()
        self.malha([(v.co.x, v.co.y, esp) for v in me.vertices], [tuple(p.vertices) for p in me.polygons], m, mx=mx)
        o.to_mesh_clear()
        bpy.data.objects.remove(o)
        bpy.data.curves.remove(c)


def para_fora(verts, faces):
    """Numa casca fechada dá para saber que lado é o de fora; na aberta, vale como foi escrita."""
    lados = set()
    for f in faces:
        for i in range(len(f)):
            lados.add((f[i - 1], f[i]))
    if len(lados) != sum(len(f) for f in faces) or any((b, a) not in lados for a, b in lados):
        return faces
    v = 0.0
    for f in faces:
        a = Vector(verts[f[0]])
        for i in range(1, len(f) - 1):
            v += a.dot(Vector(verts[f[i]]).cross(Vector(verts[f[i + 1]])))
    return [tuple(f)[::-1] for f in faces] if v < 0 else faces


def malha_regular(laços, g):
    """Triângulos parelhos: os contornos em pedaços de até `g` mm e, por dentro, pontos em fileiras desencontradas."""
    curtos = []
    for l in laços:
        out = []
        for i, a in enumerate(l):
            b = l[(i + 1) % len(l)]
            n = max(1, math.ceil(math.hypot(b[0] - a[0], b[1] - a[1]) / g))
            out += [(a[0] + (b[0] - a[0]) * j / n, a[1] + (b[1] - a[1]) * j / n) for j in range(n)]
        curtos.append(out)
    segs = [(l[i - 1], l[i]) for l in curtos for i in range(len(l))]
    pts = [p for l in curtos for p in l]
    x0, x1 = min(p[0] for p in pts), max(p[0] for p in pts)
    y0, y1 = min(p[1] for p in pts), max(p[1] for p in pts)
    dentro, passo, folga = [], g * 0.866, (g * 0.5) ** 2
    linhas = max(1, round((y1 - y0) / passo))
    for j in range(1, linhas):
        y = y0 + (y1 - y0) * j / linhas
        # Só os pedaços do contorno perto desta linha contam.
        perto = [(a, b) for a, b in segs if min(a[1], b[1]) - g < y < max(a[1], b[1]) + g]
        cruza = sorted(a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) for a, b in segs if (a[1] > y) != (b[1] > y))
        x = x0 + (g if j % 2 else g / 2)
        while x < x1:
            if sum(c < x for c in cruza) % 2:
                for a, b in perto:
                    dx, dy = b[0] - a[0], b[1] - a[1]
                    k = min(max(((x - a[0]) * dx + (y - a[1]) * dy) / max(dx * dx + dy * dy, 1e-9), 0), 1)
                    if (a[0] + dx * k - x) ** 2 + (a[1] + dy * k - y) ** 2 < folga:
                        break
                else:
                    dentro.append((x, y))
            x += g
    faces, o = [], 0
    for l in curtos:
        faces.append(list(range(o, o + len(l))))
        o += len(l)
    v, _, f, origem, _, _ = delaunay_2d_cdt([Vector(p) for p in pts + dentro], [], faces, 1, 1e-4)
    # Os pontos voltam na ordem deles: as laterais da chapa contam com isso.
    volta = {k: os[0] for k, os in enumerate(origem) if os}
    pts = pts + dentro
    tri = []
    for t in f:
        # O que cai dentro de um furo sai.
        x, y = sum(v[i].x for i in t) / 3, sum(v[i].y for i in t) / 3
        if sum((a[1] > y) != (b[1] > y) and x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) for a, b in segs) % 2:
            tri.append(tuple(volta[i] for i in t))
    return curtos, pts, tri


def limpa(l, s):
    """Tira ponto repetido e deixa o laço no sentido pedido."""
    l = [tuple(p[:2]) for p in l]
    l = [p for i, p in enumerate(l) if abs(p[0] - l[i - 1][0]) + abs(p[1] - l[i - 1][1]) > 1e-5]
    a = sum(l[i - 1][0] * p[1] - p[0] * l[i - 1][1] for i, p in enumerate(l))
    return l if a * s > 0 else l[::-1]


def ret(x0, y0, x1, y1, r=0.0, n=5):
    if r <= 0:
        return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    out = []
    for cx, cy, a in ((x1 - r, y0 + r, -90), (x1 - r, y1 - r, 0), (x0 + r, y1 - r, 90), (x0 + r, y0 + r, 180)):
        out += [(cx + r * cos(rad(a + 90 * i / n)), cy + r * sin(rad(a + 90 * i / n))) for i in range(n + 1)]
    return out


def encolhe(pts, d):
    """O mesmo contorno, `d` mm para dentro (negativo: para fora)."""
    pts = limpa(pts, 1)
    n, out = len(pts), []
    for i in range(n):
        a, b, c = Vector(pts[i - 1]), Vector(pts[i]), Vector(pts[(i + 1) % n])
        u, v = (b - a).normalized(), (c - b).normalized()
        nu, nv = Vector((-u.y, u.x)), Vector((-v.y, v.x))
        m = nu + nv
        k = max(m.dot(nu), 0.3)
        out.append(tuple(b + m * (d / k)))
    return out


def arredonda(pts, r, n=3):
    """Troca cada canto por uma curvinha."""
    out = []
    for i in range(len(pts)):
        a, b, c = Vector(pts[i - 1]), Vector(pts[i]), Vector(pts[(i + 1) % len(pts)])
        u, v = a - b, c - b
        k = min(r, u.length * 0.45, v.length * 0.45)
        p, q = b + u.normalized() * k, b + v.normalized() * k
        out += [tuple(p * (1 - t) ** 2 + b * (2 * t * (1 - t)) + q * t * t) for t in (j / n for j in range(n + 1))]
    return out


def rampa(p, fora, recuo, desce, m, mx):
    """A borda inclinada de uma parte rebaixada: do contorno, em cima, até ele encolhido, embaixo."""
    fora = limpa(fora, 1)
    dentro, n = encolhe(fora, recuo), len(fora)
    vs = [(x, y, 0) for x, y in fora] + [(x, y, -desce) for x, y in dentro]
    p.malha(vs, [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], m, mx=mx)


def circ(cx, cy, r, n=32):
    return [(cx + r * cos(TAU * i / n), cy + r * sin(TAU * i / n)) for i in range(n)]


def mover(x=0, y=0, z=0):
    return Matrix.Translation((x, y, z))


def rot(g, eixo):
    return Matrix.Rotation(rad(g), 4, eixo)


def quadro(origem, x, z):
    """Matriz que põe o plano xy local num lugar: x local aponta para `x`, a frente (z local) para `z`."""
    X, Z = Vector(x).normalized(), Vector(z).normalized()
    Y = Z.cross(X)
    m = Matrix((X, Y, Z)).transposed().to_4x4()
    m.translation = Vector(origem)
    return m


# Os planos mais usados: olhando para a face, x local vai para a direita e y local para cima.
def na_porta(x, y, z):
    return quadro((x, y, z), (1, 0, 0), (0, -1, 0))


def na_tampa(x, y, z):
    return quadro((x, y, z), (-1, 0, 0), (0, 1, 0))


def na_frente(x, y, z):
    return quadro((x, y, z), (0, 1, 0), (1, 0, 0))


def atras(x, y, z):
    return quadro((x, y, z), (0, -1, 0), (-1, 0, 0))


def em_cima(x, y, z):
    """Visto de cima com a frente do gabinete para baixo: x local vai da porta para a tampa."""
    return quadro((x, y, z), (0, 1, 0), (0, 0, 1))


# ---- do que foi montado para objetos do Blender ----
def materiais_cycles():
    ms = {}
    for nome, d in MATS.items():
        m = bpy.data.materials.new(nome)
        m.use_nodes = True
        b = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        b.inputs["Base Color"].default_value = (*d["cor"], 1)
        b.inputs["Roughness"].default_value = d["rug"]
        b.inputs["Metallic"].default_value = d["metal"]
        b.inputs["Coat Weight"].default_value = d["verniz"]
        if d["luz"]:
            b.inputs["Emission Color"].default_value = (1, 1, 1, 1)
            b.inputs["Emission Strength"].default_value = 0
        ms[nome] = m
    return ms


def objetos(ms):
    """Cria um objeto por peça, com uma camada para o desenho (mm) e outra para a posição na luz."""
    saida = {}
    for nome, p in Peca.todas.items():
        if not p.f:
            continue
        me = bpy.data.meshes.new(nome)
        me.from_pydata([v[:] for v in p.v], [], p.f)
        usados = sorted(set(p.fm), key=lambda n: MATS[n]["i"])
        for u in usados:
            me.materials.append(ms[u])
        ordem = {u: i for i, u in enumerate(usados)}
        me.polygons.foreach_set("material_index", [ordem[m] for m in p.fm])
        me.polygons.foreach_set("use_smooth", p.fs)
        uv, t = me.uv_layers.new(name="desenho"), me.attributes.new("t", "FLOAT", "POINT")
        t.data.foreach_set("value", p.t)
        co = []
        for poly in me.polygons:
            n = poly.normal
            e = max(range(3), key=lambda i: abs(n[i]))
            for li in poly.loop_indices:
                vi = me.loops[li].vertex_index
                q = p.uv[vi]
                if q is None:
                    x, y, z = p.v[vi]
                    q = ((y, z), (x, z), (x, y))[e]
                co += q
        uv.data.foreach_set("uv", co)
        o = bpy.data.objects.new(nome, me)
        bpy.context.collection.objects.link(o)
        saida[nome] = o
    return saida
