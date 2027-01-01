# Assa a luz de cada componente em cada ponto do modelo e grava o arquivo que o programa carrega.
#   blender -b --factory-startup --python assar.py -- <saida.bin> [amostras] [so-contar]
# Em tempo real a cor de um ponto é: cor do material x (ambiente + soma da cor de cada luz x o quanto ela chega ali).
import pathlib
import struct
import sys
import time
import zlib

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np

import montagem
from foto import prepara
from montagem import *

a = sys.argv[sys.argv.index("--") + 1:]
SAIDA, AMOSTRAS, SO_CONTAR = a[0], int(a[1]) if len(a) > 1 else 256, len(a) > 2
bpy.ops.wm.read_factory_settings(use_empty=True)
cena = prepara(AMOSTRAS)
cena.view_settings.view_transform = "Standard"
monta()

# As luzes: nome e em quantos trechos ela se divide ao longo da fila de LEDs.
LUZES = [(n, 1) for n, _ in VENTOINHAS + DO_RADIADOR] + [("bomba", 1), ("memoria", 2), ("faixa", 3), ("placa", 3)]
GRUPOS = [(n, k, q) for n, q in LUZES for k in range(q)]
print("grupos de luz:", len(GRUPOS))

# O piso, que recebe a luz que sai do gabinete.
piso = Peca("piso")
PISO = mat("piso", 0.030, 0.38, padrao=9)
raios = [0, 40, 80, 115, 145, 175, 205, 235, 265, 295, 330, 370, 415, 465, 520, 580, 640]
vs, fs = [(0, 0, -27.2)], []
N = 72
for r in raios[1:]:
    vs += [(r * cos(TAU * i / N), r * sin(TAU * i / N), -27.2) for i in range(N)]
fs += [(0, 1 + i, 1 + (i + 1) % N) for i in range(N)]
for q in range(len(raios) - 2):
    b, c = 1 + q * N, 1 + (q + 1) * N
    fs += [(b + i, c + i, c + (i + 1) % N, b + (i + 1) % N) for i in range(N)]
piso.malha(vs, fs, PISO, liso=True)

ms = materiais_cycles()
obs = objetos(ms)
NOMES = list(obs)
GIRA = set(ROTORES)

# ---- malha fina: triângulos com arestas curtas, para a luz ter onde morar ----
FINURA = {**{f"memoria-{i}": 9 for i in range(1, 5)}, "bomba": 9, "porta": 90, "tampa": 45, "painel": 30, "gabinete": 15, "piso": 1e9, "placa-mae": 12, "placa de video": 12, "radiador": 34}


def longa(e, L, nome):
    """Por fora do gabinete a luz varia pouco: ali as faces podem ser bem maiores."""
    c = e.calc_length()
    if c <= L:
        return False
    if nome == "gabinete":
        m = (e.verts[0].co + e.verts[1].co) / 2
        # A traseira é toda recortada: ali a luz muda de um lado do furo para o outro.
        if m.x < -226:
            return c > 13
        if m.y > 79.5 or m.y < -98.2 or m.z > 456 or m.z < 85 or m.x > 186.5:
            return c > 30
    return True


linhas = []
for i, nome in enumerate(NOMES):
    me = obs[nome].data
    me.set_sharp_from_angle(angle=rad(38))
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.triangulate(bm, faces=bm.faces[:])
    L = FINURA.get(nome, 14)
    for _ in range(9):
        longas = [e for e in bm.edges if longa(e, L, nome)]
        if not longas:
            break
        bmesh.ops.subdivide_edges(bm, edges=longas, cuts=1, use_grid_fill=False)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
    bm.to_mesh(me)
    bm.free()
    n = len(me.loops)
    vi, co, no, uv = np.empty(n, np.int32), np.empty(len(me.vertices) * 3, np.float32), np.empty(n * 3, np.float32), np.empty(n * 2, np.float32)
    me.loops.foreach_get("vertex_index", vi)
    me.vertices.foreach_get("co", co)
    me.corner_normals.foreach_get("vector", no)
    me.uv_layers["desenho"].uv.foreach_get("vector", uv)
    t = np.empty(len(me.vertices), np.float32)
    me.attributes["t"].data.foreach_get("value", t)
    mi = np.empty(len(me.polygons), np.int32)
    me.polygons.foreach_get("material_index", mi)
    tab = np.array([MATS[m.name]["i"] for m in me.materials])
    linhas.append(np.column_stack([co.reshape(-1, 3)[vi], no.reshape(-1, 3), uv.reshape(-1, 2), t[vi], np.repeat(tab[mi], 3), np.full(n, i)]))
assert len(MATS) <= 254 and len(NOMES) < 64, "o programa não lê tantos materiais ou peças"
cantos = np.concatenate(linhas)
chave = np.column_stack([np.round(cantos[:, :3] * 50), np.round(cantos[:, 3:6] * 60), np.round(cantos[:, 6:8] * 20), np.round(cantos[:, 8] * 255), cantos[:, 9:]]).astype(np.int32)
_, primeiro, ix = np.unique(chave, axis=0, return_index=True, return_inverse=True)
ix = ix.reshape(-1)
V = cantos[primeiro]
tri = ix.reshape(-1, 3)
tri = tri[(tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 0] != tri[:, 2])]
print("vertices", len(V), "triangulos", len(tri))
for i, n in enumerate(NOMES):
    q = (V[:, 10] == i).sum()
    if q > 4000:
        print("  ", n, q)
if SO_CONTAR:
    sys.exit()

# ---- onde medir: um tiquinho para dentro da face e acima dela, para não cair dentro da peça vizinha ----
P, Nn = V[:, :3].astype(np.float64), V[:, 3:6].astype(np.float64)
Nn /= np.maximum(np.linalg.norm(Nn, axis=1, keepdims=True), 1e-9)
centro = P[tri].mean(axis=1)
puxa, conta = np.zeros_like(P), np.zeros(len(P))
for c in range(3):
    np.add.at(puxa, tri[:, c], centro - P[tri[:, c]])
    np.add.at(conta, tri[:, c], 1)
puxa /= np.maximum(conta, 1)[:, None]
puxa -= Nn * (puxa * Nn).sum(axis=1, keepdims=True)
tam = np.linalg.norm(puxa, axis=1, keepdims=True)
puxa *= np.minimum(1, 1.3 / np.maximum(tam, 1e-6)) * 0.8
onde = P + puxa + Nn * 0.12
u = np.cross(Nn, np.where(np.abs(Nn[:, :1]) < 0.7, [[1.0, 0, 0]], [[0, 1.0, 0]]))
u /= np.linalg.norm(u, axis=1, keepdims=True)
w = np.cross(Nn, u)
e = 0.02
tres = np.stack([onde + u * e, onde - u * e * 0.5 + w * e * 0.866, onde - u * e * 0.5 - w * e * 0.866], axis=1).reshape(-1, 3)
branco = bpy.data.materials.new("sonda")
branco.use_nodes = True
nt = branco.node_tree
nt.nodes.clear()
d, o = nt.nodes.new("ShaderNodeBsdfDiffuse"), nt.nodes.new("ShaderNodeOutputMaterial")
d.inputs[0].default_value = (0.8, 0.8, 0.8, 1)
nt.links.new(d.outputs[0], o.inputs[0])


class Sonda:
    """Um trianglinho em cada ponto escolhido, que o Cycles ilumina sem que ele faça sombra em ninguém."""

    def __init__(self, quais):
        self.quais, n = quais, len(quais)
        malha = self.malha = bpy.data.meshes.new("sonda")
        malha.vertices.add(n * 3)
        malha.vertices.foreach_set("co", tres[(quais[:, None] * 3 + np.arange(3)).ravel()].astype(np.float32).ravel())
        malha.loops.add(n * 3)
        malha.loops.foreach_set("vertex_index", np.arange(n * 3, dtype=np.int32))
        malha.polygons.add(n)
        malha.polygons.foreach_set("loop_start", np.arange(0, n * 3, 3, dtype=np.int32))
        malha.update(calc_edges=True)
        malha.color_attributes.active_color = malha.color_attributes.new("luz", "FLOAT_COLOR", "POINT")
        malha.materials.append(branco)
        self.ob = o = bpy.data.objects.new("sonda", malha)
        bpy.context.collection.objects.link(o)
        o.visible_diffuse = o.visible_glossy = o.visible_shadow = o.visible_transmission = False
        novo = np.full(len(P), -1)
        novo[quais] = np.arange(n)
        viz = np.concatenate([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]])
        viz = novo[viz]
        self.viz = viz[(viz >= 0).all(axis=1)]

    def assa(self):
        bpy.ops.object.select_all(action="DESELECT")
        self.ob.hide_render = False
        self.ob.select_set(True)
        bpy.context.view_layer.objects.active = self.ob
        bpy.ops.object.bake(type="DIFFUSE", pass_filter={"DIRECT", "INDIRECT"}, target="VERTEX_COLORS")
        self.ob.hide_render = True
        c = np.empty(len(self.quais) * 12, np.float32)
        self.malha.color_attributes["luz"].data.foreach_get("color", c)
        v = c.reshape(-1, 3, 4)[:, :, :3].mean(axis=(1, 2)).astype(np.float64)
        # Um alisamento leve entre vizinhos da mesma face tira o chuvisco.
        for _ in range(2):
            s, n = np.zeros_like(v), np.zeros_like(v)
            for x, y in ((0, 1), (1, 0)):
                np.add.at(s, self.viz[:, x], v[self.viz[:, y]])
                np.add.at(n, self.viz[:, x], 1)
            v = v * 0.55 + 0.45 * s / np.maximum(n, 1)
        return v


tudo = Sonda(np.arange(len(P)))
assa = tudo.assa

# ---- materiais só para a luz: tudo fosco, com os furos meio transparentes e a emissão por trecho ----
chaves = {}
FURADO = {FURO_HEX: 0.62, TELA: 0.36, FURO_FINO: 0.40}
for nome, dd in MATS.items():
    m = ms[nome]
    nt = m.node_tree
    nt.nodes.clear()
    o, d = nt.nodes.new("ShaderNodeOutputMaterial"), nt.nodes.new("ShaderNodeBsdfDiffuse")
    alb = [min(0.8, c * (0.55 if dd["metal"] > 0.5 else 1) + 0.012) for c in dd["cor"]]
    cinza = sum(alb) / 3
    d.inputs[0].default_value = (cinza, cinza, cinza, 1)
    fim = d.outputs[0]
    vaza = dd["vidro"] and 1 - dd["vidro"] or FURADO.get(dd["padrao"], 0)
    if vaza:
        tr, mi = nt.nodes.new("ShaderNodeBsdfTransparent"), nt.nodes.new("ShaderNodeMixShader")
        mi.inputs[0].default_value = vaza
        nt.links.new(fim, mi.inputs[1])
        nt.links.new(tr.outputs[0], mi.inputs[2])
        fim = mi.outputs[0]
    if dd["luz"] and dd["luz"] != "led":
        q = dict(LUZES)[dd["luz"]]
        em, soma = nt.nodes.new("ShaderNodeEmission"), nt.nodes.new("ShaderNodeAddShader")
        em.inputs[1].default_value = 0
        at = nt.nodes.new("ShaderNodeAttribute")
        at.attribute_name = "t"
        def conta_(op, x, y):
            n = nt.nodes.new("ShaderNodeMath")
            n.operation = op
            for j, z in enumerate((x, y)):
                if hasattr(z, "links"):
                    nt.links.new(z, n.inputs[j])
                else:
                    n.inputs[j].default_value = z
            return n
        k = None
        if q > 1:
            m1 = conta_("MULTIPLY", at.outputs["Fac"], q - 1)
            k = conta_("SUBTRACT", m1.outputs[0], 0.0)
            ab = nt.nodes.new("ShaderNodeMath"); ab.operation = "ABSOLUTE"
            nt.links.new(k.outputs[0], ab.inputs[0])
            um = conta_("SUBTRACT", 1.0, ab.outputs[0])
            mx = conta_("MAXIMUM", um.outputs[0], 0.0)
            forca = conta_("MULTIPLY", mx.outputs[0], 0.0)
        else:
            forca = conta_("MULTIPLY", 1.0, 0.0)
        nt.links.new(forca.outputs[0], em.inputs[1])
        nt.links.new(fim, soma.inputs[0])
        nt.links.new(em.outputs[0], soma.inputs[1])
        fim = soma.outputs[0]
        chaves[nome] = (dd["luz"], k, forca, dd["forca"])
    nt.links.new(fim, o.inputs[0])

# ---- luz ambiente de estúdio ----
mundo = next(n for n in cena.world.node_tree.nodes if n.type == "BACKGROUND")
mundo.inputs[0].default_value = (1, 1, 1, 1)
estudio = []
for v, t, f in (((-0.55, -1.15, 1.25), 1.5, 1.0), ((1.35, 0.35, 0.75), 0.9, 0.42), ((-0.3, 1.3, 0.8), 1.0, 0.34)):
    l = bpy.data.lights.new("l", "AREA")
    l.size, l.energy = t * 900, f * 1.5e7
    ob = bpy.data.objects.new("l", l)
    ob.location = Vector((0, 0, 230)) + Vector(v) * 1200
    ob.rotation_euler = (Vector((0, 0, 230)) - ob.location).to_track_quat("-Z", "Y").to_euler()
    bpy.context.collection.objects.link(ob)
    estudio.append(ob)
obs["porta"].hide_render = True  # aberta ou fechada, quem escurece é o vidro na tela

cena.render.bake.target = "VERTEX_COLORS"
cena.cycles.max_bounces, cena.cycles.diffuse_bounces, cena.cycles.transparent_max_bounces = 5, 4, 12
cena.cycles.use_denoising = False
cena.cycles.sample_clamp_indirect = 6
resultado = []
t0 = time.time()
mundo.inputs[1].default_value = 0.55
resultado.append(assa())
print(f"ambiente {time.time() - t0:.1f}s media {resultado[0].mean():.3f} max {resultado[0].max():.2f}")
# Atrás do vidro da frente quase não chega luz de fora, e a chapa das ventoinhas sumiria. O olho se acostuma com o escuro; aqui, ela
# recebe uma parte da luz que teria sem o painel.
frente = np.where((P[:, 0] > 183) & (P[:, 0] < 216) & (np.abs(P[:, 1]) < 108) & np.isin(V[:, 10], [NOMES.index(n) for n in ("gabinete", "cabos", "frente-1", "frente-2", "frente-3")]))[0]
obs["painel"].hide_render = True
resultado[0][frente] += 0.42 * np.maximum(Sonda(frente).assa() - resultado[0][frente], 0)
obs["painel"].hide_render = False
# A porta também se vê aberta: a metade da dobradiça que gira com ela recebe a luz de fora, e não o escuro de quando está encostada no
# gabinete.
que_abre = {"porta": Sonda(np.where((V[:, 10] == NOMES.index("porta")) & np.isin(V[:, 9], [MATS[m]["i"] for m in (PRETO_POLIDO, PRETO_ACETINADO, PRATA)]))[0]), "alavanca": Sonda(np.where(V[:, 10] == NOMES.index("alavanca"))[0])}


def aberta(peca, coluna):
    """A luz de uma peça que se mexe, medida longe das outras."""
    antes = {n: o.hide_render for n, o in obs.items()}
    for n, o in obs.items():
        o.hide_render = n != peca
    coluna[que_abre[peca].quais] = que_abre[peca].assa()
    for n, o in obs.items():
        o.hide_render = antes[n]


aberta("porta", resultado[0])
mundo.inputs[1].default_value = 0
for ob in estudio:
    ob.hide_render = True
for nome, k, q in GRUPOS:
    for dono, no, forca, f in chaves.values():
        if no:
            no.inputs[1].default_value = k
        forca.inputs[1].default_value = f if dono == nome else 0.0
    resultado.append(assa())
    print(f"{nome} {k} {time.time() - t0:.1f}s media {resultado[-1].mean():.4f} max {resultado[-1].max():.2f}", flush=True)
# Uma luz por baixo, sem o piso: só entra na conta quando a câmera passa para baixo dele.
for _, _, forca, _ in chaves.values():
    forca.inputs[1].default_value = 0.0
obs["piso"].hide_render = True
l = bpy.data.lights.new("de baixo", "AREA")
l.size, l.energy = 1500, 1.6e7
ob = bpy.data.objects.new("de baixo", l)
ob.location = Vector((0, 0, 0)) + Vector((0.15, -0.30, -1.2)) * 1200
ob.rotation_euler = (Vector((0, 0, 0)) - ob.location).to_track_quat("-Z", "Y").to_euler()
bpy.context.collection.objects.link(ob)
resultado.append(assa())
print(f"de baixo {time.time() - t0:.1f}s media {resultado[-1].mean():.4f} max {resultado[-1].max():.2f}", flush=True)
# E cada componente sozinho, como numa bancada de estúdio: é a luz de quando se olha só para ele. O que vem depois na lista vale
# por cima: o SSD aparece na placa-mãe e também sem ela.
ob.data.energy *= 0.45
for o in estudio:
    o.hide_render = False
mundo.inputs[1].default_value = 0.55
com_pas = lambda *l: [n for v in l for n in (v, "pas " + v)]
SOZINHOS = [
    ["gabinete", "cobertura", "painel", "tampa", "porta", "faixa"],
    ["placa-mae", "alavanca", "ssd kingston", "ssd xpg"],
    ["ssd kingston"], ["ssd xpg"], ["processador"], ["fonte"], ["suporte"],
    ["bomba", "tubos", "radiador"] + com_pas("radiador-1", "radiador-2", "radiador-3"),
    [f"memoria-{i}" for i in range(1, 5)],
    ["placa de video"] + [f"pas placa-{i}" for i in range(1, 4)],
    com_pas("frente-1", "frente-3", "lado-1", "baixo-1", "tras"), com_pas("frente-2", "lado-2", "baixo-2"),
]
sozinho = np.zeros(len(P))
for grupo in SOZINHOS:
    for nome, o in obs.items():
        o.hide_render = nome not in grupo or nome == "porta"
    parte = Sonda(np.where(np.isin(V[:, 10], [NOMES.index(n) for n in grupo]))[0])
    sozinho[parte.quais] = parte.assa()
    print(f"sozinho {grupo[0]} {time.time() - t0:.1f}s media {sozinho[parte.quais].mean():.4f}", flush=True)
aberta("porta", sozinho)
aberta("alavanca", sozinho)  # a do soquete só se levanta com a placa-mãe sozinha na tela
resultado.append(sozinho)
R = np.column_stack(resultado)

# Nas pás que giram, a luz vira a média da volta: senão a sombra giraria junto.
for i, nome in enumerate(NOMES):
    if nome not in GIRA:
        continue
    q = np.where(V[:, 10] == i)[0]
    inv = np.array(Peca.todas[nome].m.inverted())
    loc = (inv @ np.column_stack([P[q], np.ones(len(q))]).T).T[:, :3]
    nz = (inv[:3, :3] @ Nn[q].T).T[:, 2]
    ch = np.column_stack([np.round(np.hypot(loc[:, 0], loc[:, 1]) / 2.5), np.round(loc[:, 2] / 5), np.round(nz * 2)]).astype(int)
    _, g = np.unique(ch, axis=0, return_inverse=True)
    g = g.reshape(-1)
    for c in range(R.shape[1]):
        s = np.bincount(g, R[q, c]) / np.bincount(g)
        R[q, c] = s[g]
    V[q, :3], V[q, 3:6] = loc, (inv[:3, :3] @ Nn[q].T).T  # o rotor vai no espaço dele

# O que nenhuma luz alcança está enterrado dentro de outra peça: fora do arquivo.
vivo = (R[:, 0] > 2e-4) | (R[:, 1:].max(axis=1) > 2e-4)
antes = len(tri)
tri = tri[vivo[tri].any(axis=1)]
usado = np.unique(tri)
novo = np.full(len(V), -1)
novo[usado] = np.arange(len(usado))
V, R, tri = V[usado], R[usado], novo[tri]
print(f"escondidos: {antes - len(tri)} triangulos; ficam {len(V)} vertices e {len(tri)} triangulos")

# ---- grava ----
teto = np.maximum(np.percentile(R, 99.8, axis=0), 1e-4)
luzes8 = np.round(np.sqrt(np.clip(R / teto, 0, 1)) * 255).astype(np.uint8)
n = len(V)
vert = np.zeros(n, dtype=[("p", "<i2", 3), ("mp", "u1", 2), ("n", "i1", 3), ("t", "u1"), ("uv", "<i2", 2), ("l", "u1", luzes8.shape[1])])
vert["p"] = np.round(V[:, :3] * 50)
vert["mp"] = np.column_stack([V[:, 9], V[:, 10]])
vert["n"] = np.round(V[:, 3:6] / np.maximum(np.linalg.norm(V[:, 3:6], axis=1, keepdims=True), 1e-9) * 127)
vert["t"] = np.round(np.clip(V[:, 8], 0, 1) * 255)
uv = V[:, 6:8]
vert["uv"] = np.round(((uv + 800) % 1600 - 800) * 20)
vert["l"] = luzes8
vidro = np.array([bool(m["vidro"]) for m in MATS.values()])
ordem = np.argsort(V[tri[:, 0], 10], kind="stable")
tri = tri[ordem]
dono, ehvidro = V[tri[:, 0], 10].astype(int), vidro[V[tri[:, 0], 9].astype(int)]
partes, fila = [], []
ini = 0
for i, nome in enumerate(NOMES):
    trechos = []
    for g in (False, True):
        sel = tri[(dono == i) & (ehvidro == g)]
        trechos += [ini, len(sel) * 3]
        ini += len(sel) * 3
        fila.append(sel)
    q = V[:, 10] == i
    lo, hi = V[q, :3].min(axis=0), V[q, :3].max(axis=0)
    m = Peca.todas[nome].m if nome in GIRA else Matrix.Identity(4)
    partes.append((nome, trechos, lo, hi, [x for l in m for x in l][:12]))
fila = np.concatenate(fila)
luz_i = {}
for i, (nome, k, q) in enumerate(GRUPOS):
    luz_i.setdefault(nome, (i, q))
b = bytearray(b"KPC1")
b += struct.pack("<6I", n, fila.size, len(MATS), len(partes), R.shape[1] - 1, vert.dtype.itemsize)
b += teto.astype("<f4").tobytes()
for m in MATS.values():
    li, lq = luz_i.get(m["luz"], (255, 0)) if m["luz"] != "led" else (254, 1)
    b += struct.pack("<8f4B", *m["cor"], m["rug"], m["metal"], m["forca"], m["vidro"], m["verniz"], m["padrao"], li, lq, 0)
for nome, tr, lo, hi, mx in partes:
    s = nome.encode()
    b += struct.pack("<B", len(s)) + s + struct.pack("<4I", *tr) + struct.pack("<6f", *lo, *hi) + struct.pack("<12f", *mx)
# Cada coluna em separado comprime bem melhor.
bruto = vert.view(np.uint8).reshape(n, -1)
dif = np.diff(bruto.astype(np.int16), axis=0, prepend=np.zeros((1, bruto.shape[1]), np.int16)).astype(np.uint8)
corpo = dif.T.tobytes()
f = fila.reshape(-1).astype(np.int64)
fd = np.diff(f, prepend=0)
fz = np.where(fd >= 0, fd * 2, -fd * 2 - 1).astype("<u4").view(np.uint8).reshape(-1, 4).T.tobytes()
z = zlib.compress(corpo + fz, 9)
b += struct.pack("<I", len(z)) + z
pathlib.Path(SAIDA).write_bytes(b)
print(f"gravou {len(b) / 1e6:.2f} MB, bruto {(len(corpo) + len(fz)) / 1e6:.1f} MB, {time.time() - t0:.0f}s")
