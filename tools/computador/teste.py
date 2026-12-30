# Foto do conjunto: blender -b --factory-startup --python teste.py -- <saida> <azimute> <altura> <distancia> <x,y,z do alvo> [lente] [sem=porta,tampa] [amostras] [forca]
import sys, pathlib, time
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from foto import *
import montagem
from montagem import *
a = sys.argv[sys.argv.index("--") + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
s = prepara(int(a[7]) if len(a) > 7 else 64, 1300, 1000)
t = time.time(); monta()
ms = materiais_cycles(); obs = objetos(ms)
for nome, d in MATS.items():
    if d["vidro"]:
        nt = ms[nome].node_tree; b = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"); o = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
        tr, mi, gl = nt.nodes.new("ShaderNodeBsdfTransparent"), nt.nodes.new("ShaderNodeMixShader"), nt.nodes.new("ShaderNodeBsdfGlossy")
        gl.inputs["Roughness"].default_value = 0.02; k = 1 - d["vidro"]; tr.inputs[0].default_value = (k, k, k, 1); mi.inputs[0].default_value = 0.05
        nt.links.new(tr.outputs[0], mi.inputs[1]); nt.links.new(gl.outputs[0], mi.inputs[2]); nt.links.new(mi.outputs[0], o.inputs[0])
    if d["padrao"] in (FURO_HEX, TELA, FURO_FINO):
        nt = ms[nome].node_tree; b = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"); b.inputs["Alpha"].default_value = {FURO_HEX: 0.42, TELA: 0.6, FURO_FINO: 0.55}[d["padrao"]]
pedidas = a[6].split("=")[1].split(",") if len(a) > 6 and "=" in a[6] else []
for n in (pedidas if not a[6].startswith("so=") else [q for q in obs if q not in pedidas]):
    if n in obs: obs[n].hide_render = True
print("montou", round(time.time() - t, 1), "s", sum(len(o.data.polygons) for o in obs.values()), "faces", sum(len(o.data.vertices) for o in obs.values()), "vertices")
alvo = [float(q) for q in a[4].split(",")]
luzes((0, 0, 230), 900, 1.3); acende(ms, {"bomba": (.9, .05, .9), "led": (.1, .1, 1), "placa": (.35, .05, 1)}, float(a[8]) if len(a) > 8 else 1.6)
camera(alvo, float(a[3]), float(a[1]), float(a[2]), float(a[5]) if len(a) > 5 else 45)
s.render.filepath = a[0]; bpy.ops.render.render(write_still=True)
