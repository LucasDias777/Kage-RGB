# Junta tudo no lugar: a posição de cada peça dentro do gabinete, medida nas fotos e no manual.
from base import *
from gabinete import *
from fonte import *
from pecas_giram import *
from placas import *
from ssds import *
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
PENTES = [(f"memoria-{i + 1}", lugar(P(x, 0)[0], P(0, MEMORIA[1])[1], ASSENTO)) for i, x in enumerate(MEMORIA[0])]
ROTORES = []


def tubos():
    """Os dois tubos: saem do lado direito da bomba, junto da base, vêm para a frente, passam por baixo dela e sobem até o radiador."""
    p = Peca("tubos")
    malha = mat("tubo trancado", 0.020, 0.55, padrao=TRANCA)
    preto, liso = mat("conector do tubo", 0.0150, 0.42), mat("luva do tubo", 0.0190, 0.34)
    x0, y0, z0 = RAD[0] - 197 + 9, RAD[1], RAD[2]
    bx, by, bz = BOMBA.translation
    for dz, ida in ((11.5, [(-62.6, 28, 322), (-62.6, 12, 309), (-70, -1, 294), (-87, -8.5, 284), (-112, -12.5, 280), (-148, -21, 286), (-176, -33, 311), (-190, -42, 344), (-194, -45, 372), (-203, y0 - 17, 396), (x0, y0 - 17, z0 - 10)]),
                    (-8.0, [(-62.0, 32, 300), (-64, 19, 286), (-75, 9, 273), (-93, 4, 266), (-116, 1, 264), (-147, -2, 276), (-173, -4, 304), (-188, 0, 342), (-194, 3, 372), (-203, y0 + 31, 396), (x0, y0 + 31, z0 - 10)])):
        # O cotovelo da bomba: o pescoço que sai do aro, a tampa redonda da ponta e a luva que gira nele.
        y, z = by - 10.0, bz + dz
        p.torno([(7.6, 0), (7.6, 3.0), (6.5, 4.2), (6.5, 15.4), (5.7, 16.2), (0, 16.2)], preto, mx=quadro((bx + 33.4, y, z), (0, 0, 1), (1, 0, 0)), lados=36)
        for r in (6.62, 6.62):
            p.torno([(r - 0.3, 5.0), (r, 5.3), (r, 6.0), (r - 0.3, 6.3)], liso, mx=quadro((bx + 33.4, y, z), (0, 0, 1), (1, 0, 0)), lados=36)
        c = Vector((bx + 42.2, y, z))
        d = Vector((0.03, -0.66, -0.75)).normalized()
        L = quadro(tuple(c), tuple(d.orthogonal()), tuple(d))
        p.torno([(5.4, 3.5), (5.4, 6.8), (7.2, 7.2), (7.5, 7.8), (7.5, 17.6), (7.2, 18.2), (6.3, 18.4)], liso, mx=L, lados=40)
        p.torno([(7.56, 15.6), (7.62, 15.9), (7.62, 16.5), (7.56, 16.8)], preto, mx=L, lados=40)
        p.tubo([tuple(c + d * 14), tuple(c + d * 21)] + ida, 6.2, malha, lados=18, passos=8)
        # A luva de cima, onde o tubo entra no radiador.
        x, w = ida[-1][0], ida[-1][1]
        p.torno([(6.3, 0), (7.2, 0.3), (7.5, 0.9), (7.5, 10.4), (6.9, 11.2)], liso, mx=mover(x, w, z0 - 15.5), lados=40)
    # O cabo chato da bomba, de quatro fios, que sobe entre ela e as memórias.
    for q in range(4):
        p.tubo([(bx + 34 + q * 0.4, by - 17 - q * 1.3, bz + 19.5), (bx + 38 + q * 0.9, by - 20 - q * 0.9, bz + 24), (bx + 43.4 + q * 1.5, by - 17 - q * 0.2, bz + 36), (bx + 46.2 + q * 1.55, by - 10, bz + 52), (bx + 47.4 + q * 1.55, by - 2, bz + 66), (bx + 45 + q * 1.55, by + 4, bz + 74)], 0.78, PLAST2, lados=6, passos=5)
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
    parafusos_dos_ssds(placa_mae()), processador(), ssd_kingston(), ssd_xpg()
    for nome, m in PENTES:
        pente(nome, m, "memoria")
    placa_video(), cabos()
    suporte(GZ + 0.2, FACE)
    for i, (x, y) in enumerate(VENT):
        rotor_placa(f"pas placa-{i + 1}", baixo(x, y))
        ROTORES.append(f"pas placa-{i + 1}")
