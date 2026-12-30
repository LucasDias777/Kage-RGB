# Junta tudo no lugar: a posição de cada peça dentro do gabinete, medida nas fotos e no manual.
from base import *
from gabinete import *
from fonte import *
from pecas_giram import *
from placas import *
from suporte import *

# nome, quadro (frente da ventoinha em z) e luz
VENTOINHAS = [
    ("frente-1", na_frente(186.4, 0, 356.5)),
    ("frente-2", na_frente(186.4, 0, 236)),
    ("frente-3", na_frente(186.4, 0, 115.5)),
    ("lado-1", na_porta(97.5, BANDEJA, 333)),
    ("lado-2", na_porta(97.5, BANDEJA, 211)),
    ("baixo-1", quadro((-141.5, -26, COBERTURA + 37.6), (1, 0, 0), (0, 0, -1))),
    ("baixo-2", quadro((-18.5, -26, COBERTURA + 37.6), (1, 0, 0), (0, 0, -1))),
    ("tras", na_frente(-227.6, -36, 335)),
]
RAD = (-17.0, -28.0, 422.0)  # centro e base do radiador
DO_RADIADOR = [(f"radiador-{i + 1}", quadro((RAD[0] + 4 + (i - 1) * 121, RAD[1], RAD[2] - 0.1), (1, 0, 0), (0, 0, -1))) for i in range(3)]
BOMBA = na_porta(SOQUETE[0], 63.5, SOQUETE[1])
PENTES = [(f"memoria-{i + 1}", na_porta(MX + P(x, 0)[0], MY - 3, MZ - P(0, 335)[1])) for i, x in enumerate((712, 738, 765, 791))]
ROTORES = []


def tubos():
    p = Peca("tubos")
    malha = mat("tubo trancado", 0.020, 0.55, padrao=TRANCA)
    x0, y0, z0 = RAD[0] - 197 + 9, RAD[1], RAD[2]
    a = [(-73, 16, 335), (-65, 15, 333), (-58.5, 13, 321), (-60, 8, 299), (-79, -4, 275), (-112, -14, 266), (-152, -24, 278), (-182, -36, 314), (x0, y0 - 14, 362), (x0, y0 - 14, z0 - 15)]
    b = [(-73, 21, 319), (-67, 21, 317), (-62.5, 19, 307), (-68, 14, 290), (-88, 6, 279), (-114, 1, 278), (-146, -3, 291), (-172, -9, 322), (x0 + 2, y0 + 12, 366), (x0, y0 + 12, z0 - 15)]
    for c in (a, b):
        p.tubo(c, 6.2, malha, lados=14, passos=8)
        d = (Vector(c[1]) - Vector(c[0])).normalized()
        M = quadro(c[0], tuple(d.orthogonal()), tuple(d))
        p.torno([(0, -4), (8.0, -4), (8.0, 5), (7.2, 5.6), (7.2, 9), (6.2, 9.4)], PLAST, mx=M, lados=28)
    return p


def monta(giram=True):
    chassi(), cobertura(), painel(), porta(), tampa(), faixa()
    for nome, m in VENTOINHAS:
        ventoinha(nome, m, nome)
        rotor_ventoinha("pas " + nome, m, nome)
        ROTORES.append("pas " + nome)
    for nome in ("baixo-1", "baixo-2"):
        pezinhos(nome)
    radiador(mover(*RAD))
    for nome, m in DO_RADIADOR:
        ventoinha_aorus(nome, m, nome)
        rotor_aorus("pas " + nome, m, nome)
        ROTORES.append("pas " + nome)
    bomba(BOMBA, "bomba")
    tubos()
    fonte()
    placa_mae(), processador(), ssd_kingston(), ssd_xpg()
    for nome, m in PENTES:
        pente(nome, m, "memoria")
    placa_video(), cabos()
    suporte(GZ + 0.2, FACE)
    for i, (x, y) in enumerate(VENT):
        rotor_placa(f"pas placa-{i + 1}", baixo(x, y))
        ROTORES.append(f"pas placa-{i + 1}")
