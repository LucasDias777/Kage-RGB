# Foto rápida de uma ou mais peças, para conferir contra a referência:
#   blender -b --factory-startup --python foto.py -- <saida.png> <funcao> [azimute] [altura] [luz 0/1]
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).parent))
import bpy
from base import *

def prepara(amostras=64, largura=1100, altura=800):
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    pr = bpy.context.preferences.addons["cycles"].preferences
    pr.compute_device_type = "OPTIX"
    pr.get_devices()
    for d in pr.devices:
        d.use = d.type == "OPTIX"
    s.cycles.device, s.cycles.samples, s.cycles.use_denoising = "GPU", amostras, True
    s.render.resolution_x, s.render.resolution_y = largura, altura
    s.view_settings.view_transform = "Standard"
    w = bpy.data.worlds.new("w"); s.world = w; w.use_nodes = True
    f = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    f.inputs[0].default_value, f.inputs[1].default_value = (0.75, 0.8, 0.9, 1), 0.10
    return s

def luzes(centro, k, forca=1.0):
    for v, t, e in (((-0.7, -1.2, 1.3), 1.2, 60), ((1.3, -0.5, 0.7), 0.6, 26), ((0.2, 1.4, 0.9), 0.8, 26)):
        l = bpy.data.lights.new("l", "AREA"); l.size, l.energy = t * k, e * k * k * forca * 1.6
        o = bpy.data.objects.new("l", l); o.location = Vector(centro) + Vector(v) * k * 1.4
        o.rotation_euler = (Vector(centro) - o.location).to_track_quat("-Z", "Y").to_euler(); bpy.context.collection.objects.link(o)

def camera(centro, dist, az, alt, lente=70):
    c = bpy.data.cameras.new("c"); c.lens, c.clip_end, c.clip_start = lente, 1e5, 1
    o = bpy.data.objects.new("c", c); a, b = rad(az), rad(alt)
    o.location = Vector(centro) + Vector((sin(a) * cos(b), -cos(a) * cos(b), sin(b))) * dist
    o.rotation_euler = (Vector(centro) - o.location).to_track_quat("-Z", "Y").to_euler()
    bpy.context.collection.objects.link(o); bpy.context.scene.camera = o
    return o

def acende(ms, cores=None, forca=3.0):
    for nome, d in MATS.items():
        if d["luz"]:
            b = next(n for n in ms[nome].node_tree.nodes if n.type == "BSDF_PRINCIPLED")
            c = (cores or {}).get(d["luz"], (0.8, 0.05, 1.0))
            b.inputs["Emission Color"].default_value = (*c, 1); b.inputs["Emission Strength"].default_value = d["forca"] * forca

def caixa_total(objs):
    ps = [o.matrix_world @ v.co for o in objs for v in o.data.vertices]
    a, b = [min(p[i] for p in ps) for i in range(3)], [max(p[i] for p in ps) for i in range(3)]
    return Vector([(x + y) / 2 for x, y in zip(a, b)]), max(y - x for x, y in zip(a, b))
