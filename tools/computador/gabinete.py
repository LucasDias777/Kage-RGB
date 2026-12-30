# MSI MPG VELOX 100R: chassi, painel da frente, porta de vidro, tampa com grade e pés.
from base import *

TOPO, TRAS, FRENTE, PORTA, TAMPA = 467.0, -231.5, 231.5, -109.5, 109.5
QUINA = 188.5  # onde o corpo termina e começa o painel da frente
BANDEJA = 79.0
COBERTURA = 87.0

VIDRO = mat("vidro da porta", 0.02, 0.03, vidro=0.34)
VIDRO_F = mat("vidro da frente", 0.02, 0.03, vidro=0.20)
FRISO = mat("friso da frente", 0.024, 0.42)
FUNDO = mat("fundo da grade", 0.006, 0.8)
AZUL = mat("led azul", (0.1, 0.1, 1), 0.4, luz="led", forca=1.0)
BRILHO_ = mat("plastico da base", 0.016, 0.30)
ESCURO_ = mat("escuro da fonte", 0.004, 0.8)
BOTAO = mat("botao escovado", 0.16, 0.35, 0.9, padrao=ESCOVADO)


def de_frente(d):
    return FRENTE - d


def do_topo(d):
    return TOPO - d


def chassi():
    p = Peca("gabinete", grade=13)
    # Tampa de cima, com o rasgo da tela, a aba de puxar e os furos dos botões.
    X = lambda d: -(FRENTE - d)  # em_cima: y local aponta para trás
    tela = [(-93.9, X(59)), (49.5, X(59)), (49.5, X(231)), (57.5, X(236)), (57.5, X(273)), (49.5, X(278)), (49.5, X(443)), (-93.9, X(443))]
    ab = lambda d, w, h, r=0.0: ret(92.5 - w / 2, X(d) - h / 2, 92.5 + w / 2, X(d) + h / 2, r, 4)
    furos = [ab(85, 17, 17, 1), ab(103, 12, 12, 1), ab(250, 11, 11, 1), ab(227, 4.2, 10, 2), ab(197, 7.4, 14.6, 0.5), ab(173, 7.4, 14.6, 0.5), circ(92.5, X(154.5), 3.7, 20), circ(92.5, X(139), 3.7, 20)]
    cx = em_cima(0, 0, TOPO - 2.2)
    p.chapa([(PORTA, X(43.2)), (TAMPA, X(43.2)), (TAMPA, X(463)), (PORTA, X(463))], [tela] + furos, 2.2, ACO, mx=cx)
    dentro = [(x + (0.9 if x < 0 else -0.9), y + (0.9 if y < X(200) else -0.9)) for x, y in tela]
    p.chapa(dentro, [], 0.2, TELA_F, mx=em_cima(0, 0, TOPO - 1.9), so_topo=True)
    p.chapa(ret(-93.9, X(59), 49.5, X(443)), [ret(-82, X(70), 38, X(430))], 0.3, FUNDO, mx=em_cima(0, 0, TOPO - 3.4), so_topo=True)
    p.chapa(ret(-104, X(45), 78, X(462)), [], 1, HEX, mx=em_cima(0, 0, TOPO - 8.5))
    # Botões e entradas.
    for d, w in ((85, 16), (103, 11), (250, 10)):
        p.caixa((de_frente(d), 92.5, TOPO - 1.6), (w, w, 3.6), BOTAO, 0.5)
    for d in (197, 173):
        p.caixa((de_frente(d), 92.5, TOPO - 5), (14.6, 7.4, 6), PLAST2, 0)
        p.caixa((de_frente(d), 94.2, TOPO - 2), (11.6, 1.9, 2.6), PLAST, 0.1)
        for s in (-1, 1):
            p.caixa((de_frente(d) + s * 6.9, 92.5, TOPO - 1.2), (0.5, 7.2, 2.4), ACO_CLARO, 0)
            p.caixa((de_frente(d), 92.5 + s * 3.4, TOPO - 1.2), (14, 0.5, 2.4), ACO_CLARO, 0)
    p.chapa(ret(-1.9, -4.8, 1.9, 4.8, 1.9), [ret(-1.4, -4.3, 1.4, 4.3, 1.4)], 2, ACO_CLARO, mx=em_cima(de_frente(227), 92.5, TOPO - 2.1))
    p.caixa((de_frente(227), 92.5, TOPO - 2), (6.4, 0.8, 2.4), PLAST2, 0.1)
    for d in (154.5, 139):
        p.torno([(3.6, -2), (3.6, 0.4), (3.0, 0.6), (1.9, 0.5), (1.8, -3)], ACO_CLARO, mx=mover(de_frente(d), 92.5, TOPO), lados=24)
        p.cil((de_frente(d), 92.5, TOPO - 3.5), 3.6, 1, PLAST2, lados=16)
    p.cil((de_frente(121), 92.5, TOPO - 0.4), 1.6, 0.8, AZUL, lados=16)
    p.cil((de_frente(121), 86, TOPO - 0.4), 0.8, 0.5, PLAST2, lados=10)
    for d, s in ((85, "POWER"), (250, "LED")):
        p.texto(s, 3.0, BRANCO, em_cima(de_frente(d), 78 if s == "POWER" else 80, TOPO))
    p.chapa(circ(0, 0, 2.6, 20), [circ(0, 0, 2.2, 20)], 0.1, BRANCO, mx=em_cima(de_frente(103), 78, TOPO), so_topo=True)
    p.texto("R", 3.0, BRANCO, em_cima(de_frente(103), 78, TOPO))
    for d in (227, 197, 173):
        p.texto("SS", 2.2, BRANCO, em_cima(de_frente(d), 77, TOPO), inclina=0.3)
        p.caixa((de_frente(d), 82, TOPO + 0.05), (0.5, 5, 0.1), BRANCO, 0)
        p.caixa((de_frente(d) + 0.9, 82, TOPO + 0.05), (0.4, 2, 0.1), BRANCO, 0)
        p.cil((de_frente(d), 79.6, TOPO), 0.7, 0.1, BRANCO, lados=10, chanfro=0)
    p.chapa(ret(-1, -0.6, 1, 2.6, 1), [], 0.1, BRANCO, mx=em_cima(de_frente(154.5), 78, TOPO), so_topo=True)
    p.torno([(1.6, 0), (1.6, 0.1), (2.1, 0.1), (2.1, 0)][::-1], BRANCO, mx=em_cima(de_frente(139), 78, TOPO), a0=0, a1=PI, lados=12)
    p.chapa(ret(-1.3, -1.8, 1.3, 1.8, 0.8), [ret(-0.9, -1.4, 0.9, 1.4, 0.5)], 0.1, BRANCO, mx=em_cima(de_frente(121), 78, TOPO), so_topo=True)

    # Traseira, vista de trás: x local vai da tampa para a porta. Medidas do manual e da foto.
    T = atras(TRAS + 1.2, 0, 0)
    ent = ret(-79, 261.5, -25, 416.5, 5)
    # A grade do exaustor: um retângulo com um recorte em cada canto, onde ficam os rasgos dos parafusos.
    x0, x1, z0, z1, rx, rz, rl = -22.8, 98.5, 266.0, 411.0, 17.5, 46.0, 12.8
    grade = [(x0 + rl, z0), (x1 - rx, z0), (x1 - rx, z0 + rz - 4), (x1 - rx + 4, z0 + rz), (x1, z0 + rz), (x1, z1 - rz), (x1 - rx + 4, z1 - rz), (x1 - rx, z1 - rz + 4), (x1 - rx, z1), (x0 + rl, z1), (x0 + rl, z1 - rz + 4), (x0 + rl - 4, z1 - rz), (x0, z1 - rz), (x0, z0 + rz), (x0 + rl - 4, z0 + rz), (x0 + rl, z0 + rz - 4)]
    grade = arredonda(grade, 3.6)
    rasgos = [ret(cx - 4.2, cz - 17, cx + 4.2, cz + 17, 4.2) for cx in (-16.5, 88.5) for cz in (z0 + 21, z1 - 21)]
    ranhuras, tira, fonte = ret(-77, 116, 30, 259, 2), ret(38, 118, 90, 256, 3), ret(-72, 5, 78, 85, 3)
    p.chapa([(-106.6, 1), (104.5, 1), (104.5, TOPO - 14), (80, TOPO - 14), (74, TOPO - 17), (-106.6, TOPO - 17)], [ent, grade, ranhuras, tira, fonte] + rasgos, 1.2, ACO, mx=T)
    # A grade fica rebaixada, com a borda em rampa; os furos vêm no fundo.
    rampa(p, grade, 2.6, 2.4, ACO, T @ mover(z=1.2))
    p.chapa(encolhe(grade, 2.6), [], 0.5, HEX, mx=T @ mover(z=-1.7))
    rampa(p, tira, 1.6, 1.4, ACO, T @ mover(z=1.2))
    p.chapa(encolhe(tira, 1.6), [], 0.5, HEX, mx=T @ mover(z=-0.7))
    rampa(p, ent, 1.2, 2.6, ACO, T @ mover(z=1.2))
    for r in rasgos:
        # A borda saltada de cada rasgo e o parafuso prateado da ventoinha dentro dele.
        p.chapa(encolhe(r, -2.0), [r], 0.7, ACO, mx=T @ mover(z=1.2))
    for y in (-88.5, 16.5):
        for z in (335 - 52.5, 335 + 52.5):
            p.cil((TRAS + 0.6, y, z), 4.1, 1.8, ACO_CLARO, eixo="-x", lados=24)
            p.caixa((TRAS - 1.25, y, z), (0.2, 4.6, 0.9), PLAST2, 0)
            p.caixa((TRAS - 1.25, y, z), (0.2, 0.9, 4.6), PLAST2, 0)
    # A dobra da tampa de cima desce sobre a traseira, com o vinco e o parafuso.
    p.chapa([(-106.6, TOPO - 17), (74, TOPO - 17), (80, TOPO - 14), (104.5, TOPO - 14), (104.5, TOPO - 2.2), (-106.6, TOPO - 2.2)], [], 0.9, ACO, mx=T @ mover(z=1.2))
    # As tampas dos slots: chapas furadas, com a régua entre uma e outra.
    furada = mat("tampa de slot", 0.018, 0.55, padrao=FURO_FINO)
    for i in range(7):
        z = 249.4 - 20.32 * i
        if i < 6:
            p.caixa((TRAS + 0.9, 24, z - 10.16), (1.4, 105, 1.6), ACO, 0.3)
        if i in (1, 2, 3):
            continue
        p.chapa(ret(-75, z - 8.6, 28, z + 8.6, 1), [ret(-70, z - 6, 8, z + 6, 1.5)], 0.9, ACO, mx=T @ mover(z=-0.7))
        p.chapa(ret(-70, z - 6, 8, z + 6, 1.5), [], 0.4, furada, mx=T @ mover(z=-0.5))
    for i in range(7):
        z = 249.4 - 20.32 * i
        p.cil((TRAS - 0.2, -21, z), 3.6, 2.2, ACO_CLARO, eixo="-x", lados=18)
        p.caixa((TRAS - 2.45, -21, z), (0.2, 4.4, 0.8), PLAST2, 0)
        p.caixa((TRAS - 2.45, -21, z), (0.2, 0.8, 4.4), PLAST2, 0)
    # A abertura da fonte, com os quatro parafusos dela.
    for px, z in ((-66, 79), (72, 79), (-66, 12), (72, 12)):
        p.chapa([(px - 6, z - 6), (px + 6, z - 6), (px + 6, z + 6), (px - 6, z + 6)], [], 1.0, ACO, mx=T @ mover(z=0.1))
        p.cil((TRAS + 0.2, -px, z), 3.6, 2.2, PLAST2, eixo="-x", lados=18)
        p.caixa((TRAS - 2.05, -px, z), (0.2, 4.2, 0.8), ESCURO_, 0)
        p.caixa((TRAS - 2.05, -px, z), (0.2, 0.8, 4.2), ESCURO_, 0)
    # Parafusos espalhados.
    for y, z, fora in ((-30, TOPO - 8.5, 0.9), (52, 430, 0), (98, 252, 0), (-98, 256, 0), (96, 20, 0), (-94, 92, 0)):
        p.cil((TRAS + 0.2 - fora, y, z), 3.2, 1.6, ACO_CLARO, eixo="-x", lados=16)
        p.caixa((TRAS - 1.45 - fora, y, z), (0.2, 3.4, 0.7), PLAST2, 0)
        p.caixa((TRAS - 1.45 - fora, y, z), (0.2, 0.7, 3.4), PLAST2, 0)

    # O fundo, medido numa foto de baixo: B leva os pontos dela para o gabinete (a traseira fica em cima na foto).
    B = lambda x, y: (TRAS + (y - 108) / 2.283, (365 - x) / 2.283)
    F = quadro((0, 0, 0), (1, 0, 0), (0, 0, -1))  # olhando de baixo: y local vai para a porta
    def fb(pts, furos, esp, m, z, **k):
        l = lambda q: [(B(x, y)[0], -B(x, y)[1]) for x, y in q]
        p.chapa(l(pts), [l(f) for f in furos], esp, m, mx=F @ mover(z=z), **k)
    caixa_ = lambda x, y, w, h, r=0: arredonda(ret(x - w / 2, y - h / 2, x + w / 2, y + h / 2), r, 3) if r else ret(x - w / 2, y - h / 2, x + w / 2, y + h / 2)
    boca = [B(x, y) for x, y in caixa_(366, 390, 250, 236, 12)]
    ganchos = [caixa_(x, y, 26, 24, 2) for x in (250, 480) for y in (662, 731, 882)]
    soltos = [circ(360, 731, 4, 14)]
    p.chapa(ret(TRAS + 1, PORTA + 2, QUINA, TAMPA - 2), [boca] + [[B(x, y) for x, y in f] for f in ganchos + soltos], 1.5, ACO, mx=mover())
    p.chapa(boca, [], 0.6, HEX, mx=mover(z=0.4))
    for x, y, w, h in [(q[0], q[1], 26, 24) for q in ((250, 662), (480, 662), (250, 731), (480, 731), (250, 882), (480, 882))]:
        fb([(x - 2, y - 7), (x + 13, y - 10), (x + 13, y + 10), (x - 2, y + 7)], [], 1.0, ACO, -0.6)
    # O relevo em volta dos encaixes da gaiola de discos.
    fb(caixa_(365, 740, 320, 374, 9), [caixa_(365, 740, 312, 366, 7)], 1.0, ACO, 0)
    for x, y in ((360, 662), (360, 882), (588, 589)):
        a, b = B(x, y)
        p.cil((a, b, 0.1), 3.4, 1.3, ACO_CLARO, eixo="-z", lados=20)
        for g in (0, 90):
            p.caixa((0, 0, 0), (3.6, 0.8, 0.1), PLAST2, 0, giro=quadro((a, b, -1.25), (1, 0, 0), (0, 0, -1)) @ rot(g + 15, "Z"))
    # O filtro da fonte: moldura com colmeias grandes de pé, a tela por dentro, as presilhas e a aba de puxar.
    quadro_ = caixa_(363.5, 372, 317, 336, 14)
    janela, vidros, lado = (232, 212, 501, 516), [], 100 / 3 ** 0.5
    for fila in range(-1, 5):
        cy = 233 + fila * 87
        for col in range(-1, 5):
            cx = 265 + col * 100 + (0 if fila % 2 else 50)
            q = [(cx + (lado - 5) * sin(rad(60 * k)), cy + (lado - 5) * cos(rad(60 * k))) for k in range(6)]
            q = [(min(max(x, janela[0]), janela[2]), min(max(y, janela[1]), janela[3])) for x, y in q]
            limpo = [a for n, a in enumerate(q) if math.dist(a, q[n - 1]) > 1.2]
            area = abs(sum(limpo[n - 1][0] * a[1] - a[0] * limpo[n - 1][1] for n, a in enumerate(limpo))) / 2 if len(limpo) > 2 else 0
            if area > 260:
                vidros.append(limpo)
    fb(quadro_, vidros, 3.4, PLAST, 0.3)
    fb(caixa_(366, 364, 280, 312), [], 0.2, TELA_F, 1.0, so_topo=True)
    for x in (209, 518):
        for y in (328, 455):
            fb(caixa_(x, y, 14, 30, 3), [], 4.4, ACO, 0)
    fb(caixa_(365, 538, 108, 15, 4), [], 4.2, PLAST, 0)
    puxa = [(TRAS - 0.5, 48, -3), (TRAS - 0.5, -47, -3), (TRAS - 1.5, -41, -11), (TRAS - 1.5, 42, -11)]
    p.malha(puxa + [(x + 2.6, y, z) for x, y, z in puxa], [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], PLAST)
    # A gaiola dos discos, embaixo da cobertura.
    for y in (-62, 62):
        p.chapa(ret(24, 2, 168, 58, 2), [ret(40, 12, 152, 18, 3), ret(40, 36, 152, 42, 3)], 1.2, ACO2, mx=na_porta(0, y, 0))
    p.chapa(ret(24, -62, 168, 62, 2), [], 1.2, ACO2, mx=mover(z=57))
    M = na_porta(0, BANDEJA + 1, 0)
    furos = [ret(22, 290, 32, 352, 5), ret(22, 180, 32, 242, 5), ret(-200, 424, -170, 442, 5), ret(-120, 424, -90, 442, 5), ret(40, 424, 70, 442, 5), ret(-90, 96, -50, 112, 5)]
    lado = [circ(97.5, z, 55, 40) for z in (333, 211)]
    p.chapa(ret(TRAS + 1.2, COBERTURA, QUINA, TOPO - 8), furos + lado, 1, ACO2, mx=M)
    for f in furos:
        p.chapa(f, [], 0.5, BORRACHA, mx=M @ mover(z=0.1))
    for l in lado:
        p.chapa(l, [], 0.6, HEX, mx=M)
    for x in (50, 90, 130, 170):
        for z in (381, 240, 112):
            p.chapa(ret(x - 2.2, z - 8, x + 2.2, z + 8, 2.2), [], 0.3, FUNDO, mx=M @ mover(z=0.8), so_topo=True)
    p.chapa(ret(TRAS + 1.2, 1, QUINA, COBERTURA), [], 1, ACO2, mx=na_porta(0, BANDEJA + 1, 0))
    chapa_da_frente(p)
    # O vão atrás da bandeja: moldura do lado da tampa e as travessas do vão da porta.
    for z0, z1 in ((1.5, 12), (TOPO - 20, TOPO - 2.2)):
        p.caixa(((TRAS + QUINA) / 2, PORTA + 6.5, (z0 + z1) / 2), (QUINA - TRAS - 2, 2, z1 - z0), ACO2, 0.4)
        p.caixa(((TRAS + QUINA) / 2, TAMPA - 4, (z0 + z1) / 2), (QUINA - TRAS - 2, 2, z1 - z0), ACO2, 0.4)
    p.caixa((QUINA - 6, PORTA + 6.5, TOPO / 2), (12, 2, TOPO - 10), ACO2, 0.4)
    p.caixa((TRAS + 5, PORTA + 6.5, TOPO / 2), (9, 2, TOPO - 10), ACO2, 0.4)

    # As duas bases: uma tira larga que desce de um canto, apoia, sobe numa ponte no meio e desce do outro lado.
    for (t0, t1), (b0, b1), (m0, m1) in (((96, 187), (124, 183), (126, 181)), ((-231, -140), (-224, -166), (-222, -166))):
        base_em_tira(p, t0, t1, b0, b1, m0, m1)

    # Dobradiças da porta e parafusos de mão da tampa.
    for a, b in ((41, 86), (394, 438)):
        m = do_topo((a + b) / 2)
        for z, h in ((m + (b - a) / 4 + 0.4, (b - a) / 2 - 0.8), (m - (b - a) / 4 - 0.4, (b - a) / 2 - 0.8)):
            p.caixa((TRAS - 5.2, PORTA + 6.0, z), (10.4, 15, h), BRILHO, 1.8)
            p.cil((TRAS - 7.2, PORTA - 0.6, z - h / 2), 3.4, h, BRILHO, lados=24)
    for z in (50, 417):
        p.cil((TRAS, TAMPA - 9, do_topo(z)), 3.4, 3.0, PLAST2, eixo="-x", lados=24)
        p.torno([(0, 0), (4.6, 0), (5.2, 0.6), (5.2, 9.2), (4.6, 10), (0, 10)], mat("parafuso de mao", (0.46, 0.42, 0.34), 0.42, 0.9), mx=mover(TRAS - 2.4, TAMPA - 9, do_topo(z)) @ rot(-90, "Y"), lados=22, liso=False)
        p.caixa((TRAS - 12.5, TAMPA - 9, do_topo(z)), (0.3, 5.0, 1.0), PLAST2, 0)
        p.caixa((TRAS - 12.5, TAMPA - 9, do_topo(z)), (0.3, 1.0, 5.0), PLAST2, 0)
        p.caixa((TRAS - 1.0, TAMPA - 4.2, do_topo(z) + 9), (2.2, 5.0, 12), ACO_CLARO, 0.6)
    return p


def chapa_da_frente(p):
    """A chapa em que as ventoinhas da frente se prendem por fora: uma abertura só, os rasgos de cada lado e os encaixes do painel.
    Medida na foto do gabinete sem o painel; C leva os pontos dela para o gabinete."""
    C = lambda x, y: ((x - 414) / 3.56, TOPO - (y - 5) / 3.52)
    F = na_frente(QUINA - 3.5, 0, 0)
    def caixa_(x0, y0, x1, y1, r):
        (a, b), (c, d) = C(x0, y1), C(x1, y0)
        return arredonda(ret(a, b, c, d), r, 4)
    boca = caixa_(255, 105, 569, 1530, 4)
    furos = [boca]
    # Duas fileiras de rasgos de cada lado: a de dentro para ventoinha de 120 mm, a de fora para a de 140.
    for x in (52.4, 62.4):
        for s in (-1, 1):
            for z0, z1 in ((36, 74), (78, 116), (120, 158), (162, 200), (204, 242), (246, 284), (288, 326), (330, 368), (372, 410), (414, 437)):
                furos.append(ret(s * x - 1.9, z0, s * x + 1.9, z1, 1.9))
            furos.append(circ(s * x, 30.5, 1.5, 12))
    for x, y, r in ((86, 86, 11), (80, 155, 17), (80, 572, 17), (80, 1060, 17), (80, 1375, 11), (80, 1547, 17), (743, 88, 16), (743, 260, 12), (743, 573, 17), (743, 1062, 17), (743, 1375, 13), (743, 1548, 17)):
        a, b = C(x, y)
        furos.append(circ(a, b, r / 3.56, 24))
    encaixes = [(62, 205, 102, 272), (62, 783, 102, 855), (62, 1427, 102, 1500), (724, 138, 762, 205), (724, 783, 762, 852), (724, 1430, 762, 1496)]
    furos += [caixa_(*e, 0.8) for e in encaixes]
    furos += [caixa_(712, 330, 762, 506, 5), caixa_(706, 1243, 762, 1348, 5), caixa_(682, 1492, 704, 1576, 2.9)]
    chapa = mat("chapa da frente", 0.034, 0.46)
    p.chapa(ret(-107, 2, 107, TOPO - 2.5), furos, 1.2, chapa, mx=F)
    # O relevo em volta da área das ventoinhas, um degrau de borda redonda.
    fora, dentro = caixa_(163, 75, 665, 1560, 7), caixa_(170, 82, 658, 1553, 6)
    p.chapa(fora, [dentro], 1.5, chapa, mx=F @ mover(z=1.2))
    # A orelha de cima e as presilhas onde o painel encaixa.
    p.chapa(caixa_(76, 12, 750, 36, 1.5), [], 3.0, ACO2, mx=F @ mover(z=1.2))
    for x0, y0, x1, y1 in encaixes:
        for y in (y0 - 5, y1 + 5):
            a, b = C((x0 + x1) / 2, y)
            p.caixa((0, 0, 0), (12.4, 2.2, 1.6), chapa, 0.4, giro=F @ mover(a, b, 1.8))
    for x, y in ((413, 22), (713, 118), (713, 670), (133, 1292), (100, 1325), (710, 1223), (100, 1587)):
        a, b = C(x, y)
        o = F @ mover(a, b, 1.2 if y > 40 else 4.2)
        p.cil(tuple(o.translation), 2.7, 1.2, ACO_CLARO, eixo="x", lados=18)
        for g in (0, 90):
            p.caixa((0, 0, 0), (2.8, 0.6, 0.1), PLAST2, 0, giro=o @ mover(z=1.22) @ rot(g + 30, "Z"))


def base_em_tira(p, t0, t1, b0, b1, m0, m1, esp=3.0):
    """t: de onde a onde ela vai junto do gabinete; b: no apoio; m: na ponte."""
    corte = [(-109.0, 0.0, t0, t1), (-99.0, -23.4, b0, b1), (-57.0, -23.4, b0, b1), (-48.0, -14.0, m0, m1)]
    corte += [(-y, z, a, b) for y, z, a, b in corte[::-1]]
    n = len(corte)
    # A face de dentro acompanha a de fora a `esp` mm.
    fora = [Vector((y, z)) for y, z, _, _ in corte]
    dentro = []
    for i, q in enumerate(fora):
        u = (q - fora[i - 1]).normalized() if i else None
        v = (fora[i + 1] - q).normalized() if i + 1 < n else None
        nu, nv = (Vector((-w.y, w.x)) if w else None for w in (u, v))
        m = (nu + nv) if nu and nv else (nu or nv) * 2
        k = max(m.dot(nu or nv), 0.6)
        dentro.append(q + m * (esp / k))
    vs, fs = [], []
    for (y, z, a, b), d in zip(corte, dentro):
        d.y = min(d.y, 0.0)
        vs += [(a, y, z), (b, y, z), (b, d.x, d.y), (a, d.x, d.y)]
    for i in range(n - 1):
        o = i * 4
        fs += [(o + j, o + (j + 1) % 4, o + 4 + (j + 1) % 4, o + 4 + j) for j in range(4)]
    fs += [(3, 2, 1, 0), (4 * n - 4, 4 * n - 3, 4 * n - 2, 4 * n - 1)]
    p.malha(vs, fs, BRILHO_)
    # As sapatas ovais de borracha e os furos dos parafusos.
    G = quadro((0, 0, -23.4), (1, 0, 0), (0, 0, -1))
    meio = (b0 + b1) / 2
    for s in (-1, 1):
        oval = arredonda([(meio - 18, s * 74.5 - 10), (meio + 18, s * 74.5 - 10), (meio + 18, s * 74.5 + 10), (meio - 18, s * 74.5 + 10)], 9.6, 8)
        p.chapa(oval, [], 3.8, BORRACHA, mx=G)
        p.chapa(circ(meio + (12 if meio > 0 else -11), s * 94.5, 4.3, 24), [], 0.05, ESCURO_, mx=G, so_topo=True)
    H = quadro((0, 0, -14.0), (1, 0, 0), (0, 0, -1))
    fundo_ = meio - 12 if meio > 0 else meio + 14
    for x, y, r in ((fundo_, 0, 4.6), (meio + (3 if meio > 0 else 0), 36, 2.2), (meio + (3 if meio > 0 else 0), -36, 2.2)):
        p.chapa(circ(x, y, r, 24), [], 0.05, ESCURO_, mx=H, so_topo=True)


def cobertura():
    p = Peca("cobertura", grade=13)
    # Cobertura da fonte: o teto furado, a face da porta e o degrau onde corre a faixa de luz.
    y0 = -97.0
    p.chapa(ret(TRAS + 1.2, y0, 160, BANDEJA), [ret(-206, -84, 128, 62, 4)], 1.2, ACO2, mx=mover(z=COBERTURA - 1.2))
    p.chapa(ret(-206, -84, 128, 62, 4), [], 0.8, HEX, mx=mover(z=COBERTURA - 1.2))
    janela = ret(-222, 17, -94, 72, 9)
    p.chapa(ret(TRAS + 1.2, 2, QUINA - 1, COBERTURA), [janela], 1.2, ACO2, mx=na_porta(0, y0 + 1.2, 0))
    face = [(TRAS + 1.2, 6), (QUINA - 1, 6), (QUINA - 1, 67.4), (-69, 67.4), (-83, 81.4), (TRAS + 1.2, 81.4)]
    p.chapa(face, [janela], 2.0, ACO, mx=na_porta(0, y0, 0))
    rampa(p, janela, 2.6, 2.0, ACO, na_porta(0, y0 - 2.0, 0))
    return p


def painel():
    p = Peca("painel", grade=20)
    z0, z1 = 0.5, TOPO
    # Paredes com a zona das nervuras aberta. Medidas: d = distância da frente, h = distância do topo.
    for s in (-1, 1):
        L = na_tampa(0, TAMPA - 1.6, 0) if s > 0 else na_porta(0, PORTA + 1.6, 0)
        fx = lambda d: (-1 if s > 0 else 1) * de_frente(d)
        # As aletas acompanham o vidro da frente, que é na diagonal: do lado da porta elas ficam mais no alto.
        sobe = 0 if s > 0 else 69
        abre = [(fx(18.5), do_topo(97.5 - sobe)), (fx(39), do_topo(90.5 - sobe)), (fx(39), do_topo(440 - sobe)), (fx(18.5), do_topo(447 - sobe))]
        p.chapa([(fx(12), z0), (fx(42.9), z0), (fx(42.9), z1), (fx(12), z1)], [abre], 1.6, FRISO, mx=L)
        p.chapa(abre, [], 0.3, FINO, mx=L @ mover(z=0.1), so_topo=True)
        for i in range(46):
            h = 95.3 - sobe + i * 7.62
            k = 1.5
            q = [(fx(19), do_topo(h + 6.2)), (fx(38.6), do_topo(h - 0.4)), (fx(38.6), do_topo(h + 3.0)), (fx(19), do_topo(h + 9.6))]
            if h + 9.6 < 447 - sobe:
                p.chapa(q, [], k, FRISO, mx=L @ mover(z=0.1))
        # O chanfro do canto, também com nervuras no meio.
        a, b = Vector((de_frente(12), s * TAMPA, 0)), Vector((de_frente(0), s * (TAMPA - 12), 0))
        n = Vector((1, s, 0)).normalized()
        C = quadro(tuple((a + b) / 2), (0, 0, 1), tuple(n))
        w = (b - a).length / 2
        p.chapa(ret(z0, -w, do_topo(450 - sobe), w), [], 1.2, FRISO, mx=C @ mover(z=-1.2))
        p.chapa(ret(do_topo(92 - sobe), -w, z1 - 4.7, w), [], 1.2, FRISO, mx=C @ mover(z=-1.2))
        p.chapa(ret(do_topo(450 - sobe), -w, do_topo(92 - sobe), w), [], 1.0, FUNDO, mx=C @ mover(z=-3.4))
        for i in range(47):
            h = 95 - sobe + i * 7.62
            p.caixa((0, 0, 0), (3.6, 2 * w - 0.6, 2.6), FRISO, 0.7, giro=C @ mover(do_topo(h), 0, -1.4))
        # Fecha o canto inclinado de cima.
        q = [(de_frente(12), s * TAMPA, z1), (de_frente(0), s * (TAMPA - 12), z1 - 4.7), (de_frente(12), s * (TAMPA - 12), z1), (de_frente(12), s * TAMPA, z1 - 4.8)]
        fs = [(0, 2, 1), (0, 1, 3)]
        p.malha(q, fs if s > 0 else [f[::-1] for f in fs], FRISO)
    # Rosto: a peça de cima e a de baixo, com o vidro na diagonal.
    R = na_frente(FRENTE - 3.2, 0, 0)
    Y = lambda d: PORTA + d
    topo_v, base_v = [(15.2, 26.2), (204, 94.4)], [(204, 441.5), (15.2, 374)]
    g = lambda l: [(Y(d), do_topo(h)) for d, h in l]
    vidro = g(topo_v + base_v)
    p.chapa([(Y(12), z0 + 3), (Y(207), z0 + 3), (Y(207), z1 - 4.7), (Y(12), z1 - 4.7)], [vidro], 3.2, FRISO, mx=R)
    # Uma linha rebaixada em volta do vidro e o próprio vidro.
    p.chapa([(x * 1.0, z) for x, z in vidro], [], 2.0, VIDRO_F, mx=R @ mover(z=-0.6))
    # A pintura preta por trás do vidro, uma faixa de 2 cm em toda a volta.
    p.chapa(encolhe(vidro, -4), [encolhe(vidro, 20.5)], 0.3, mat("borda do vidro", 0.006, 0.25), mx=R @ mover(z=-1.2), so_topo=True)
    # Teto e fundo do painel: as nervuras correm no plano e continuam pela quina inclinada até a face.
    for alto in (True, False):
        lado = Matrix.Identity(4) if alto else Matrix.Translation((0, 0, z1 + z0)) @ Matrix.Scale(-1, 4, (0, 0, 1))
        p.chapa([(de_frente(42.9), -TAMPA), (de_frente(12), -TAMPA), (de_frente(12), TAMPA), (de_frente(42.9), TAMPA)], [], 1.1, FRISO, mx=lado @ mover(z=z1 - 2.6))
        for a, b in ((-TAMPA, -101), (101, TAMPA)):
            p.caixa((de_frente(27.4), (a + b) / 2, z1 - 0.7), (31, b - a, 1.4), FRISO, 0.3) if alto else p.caixa((de_frente(27.4), (a + b) / 2, z0 + 0.7), (31, b - a, 1.4), FRISO, 0.3)
        p.caixa((de_frente(41.5), 0, z1 - 0.7 if alto else z0 + 0.7), (2.7, 207, 1.4), FRISO, 0.3)
        G = Matrix.Rotation(math.atan2(4.7, 12), 4, "Y")
        for i in range(36):
            y, passo = -99.5 + i * 199 / 35, 199 / 35
            # O fundo de cada vão, na chapa e na quina: em tiras, para nenhuma ponta cair embaixo de uma nervura.
            if i < 35:
                a, b = y + 1.55, y + passo - 1.55
                q = [(de_frente(40.2), z1 - 1.2), (de_frente(12.4), z1 - 1.2)] + ([(de_frente(0.9), z1 - 6.0)] if -98 < a and b < 98 else [])
                p.malha([(x, v, z) for x, z in q for v in (a, b)], [(2 * j, 2 * j + 2, 2 * j + 3, 2 * j + 1) for j in range(len(q) - 1)], FRISO, mx=lado)
            # Embaixo há um rebaixo no meio, para a mão puxar o painel.
            curta = not alto and abs(y) < 42
            p.caixa((0, 0, 0), (15.0 if curta else 27.6, 3.1, 1.5), FRISO, 0.5, giro=lado @ mover(de_frente(19.7 if curta else 26.0), y, z1 - 0.75))
            if abs(y) < 97.5:
                p.caixa((0, 0, 0), (12.9, 3.1, 1.5), FRISO, 0.5, giro=lado @ mover(de_frente(6.2), y, z1 - 3.0) @ G)
    p.chapa(arredonda([(de_frente(41), -42), (de_frente(27.8), -42), (de_frente(27.8), 42), (de_frente(41), 42)], 2, 3), [], 0.1, FUNDO, mx=quadro((0, 0, z0 + 1.3), (1, 0, 0), (0, 0, -1)), so_topo=True)
    # O escudo do dragão e o MPG.
    E = na_frente(FRENTE, Y(177.8), do_topo(41.4))
    p.marca("dragao", 33.6, mat("dragao", 0.55, 0.35, 0.6), E @ mover(z=0.35), esp=0.5)
    p.marca("mpg", 50, mat("letreiro mpg", 0.30, 0.4, 0.5), na_frente(FRENTE, Y(52), 19), esp=0.3)
    return p


def porta():
    p = Peca("porta")
    x0, x1, h0, h1 = TRAS + 0.5, QUINA - 0.6, 4.5, TOPO - 3.5
    p.chapa(ret(x0, h0, x1, h1, 1.5), [], 4.0, VIDRO, mx=na_porta(0, PORTA + 4, 0))
    p.chapa(ret(x0 + 0.2, h0 + 0.2, x1 - 0.2, h1 - 0.2, 1.4), [ret(x0 + 27, h0 + 26, x1 - 34, h1 - 22, 1)], 0.6, mat("moldura da porta", 0.006, 0.22), mx=na_porta(0, PORTA + 4.7, 0))
    p.caixa((de_frente(55.5), PORTA - 4.6, do_topo(233.5)), (11, 9.6, 79), PLAST, 2.4)
    return p


def tampa():
    p = Peca("tampa", grade=26)
    fendas = json.loads((AQUI / "lado-fendas.json").read_text())
    X = lambda d: -de_frente(d)
    furos = []
    for d, h, w, alt in fendas:
        s = w * 0.302
        furos.append([(X(d), do_topo(h + s)), (X(d + w), do_topo(h)), (X(d + w), do_topo(h + alt - s)), (X(d), do_topo(h + alt))])
    quadro_ = [(X(73.4), do_topo(76.6)), (X(167.8), do_topo(42)), (X(167.8), do_topo(370)), (X(73.4), do_topo(405))]
    T = na_tampa(0, TAMPA - 2.2, 0)
    p.chapa(ret(X(43.2), 1, X(463), TOPO - 2.3), [quadro_], 2.2, ACO, mx=T)
    p.chapa(quadro_, furos, 1.0, ACO, mx=T @ mover(z=0.2))
    p.chapa(quadro_, [], 0.2, TELA_F, mx=T @ mover(z=-0.3), so_topo=True)
    return p


def faixa():
    """A faixa de LED na borda da cobertura da fonte."""
    p = Peca("faixa")
    y = -99.2
    pts = [(TRAS + 1.6, 84.4), (-84, 84.4), (-70, 70.4), (QUINA - 1.6, 70.4)]
    fila = []
    for (a, b), (c, d) in zip(pts, pts[1:]):
        n = max(2, int(math.hypot(c - a, d - b) / 8))
        fila += [(a + (c - a) * i / n, b + (d - b) * i / n) for i in range(n)]
    fila.append(pts[-1])
    larg, m = 1.7, mat("luz faixa", 0.5, 0.35, luz="faixa", forca=1.3)
    vs = []
    for i, (x, z) in enumerate(fila):
        a, b = fila[max(i - 1, 0)], fila[min(i + 1, len(fila) - 1)]
        d = Vector((b[0] - a[0], b[1] - a[1])).normalized()
        nx, nz = -d.y * larg, d.x * larg
        vs += [(x - nx, y + 2.4, z - nz), (x - nx, y + 0.4, z - nz), (x - nx * 0.5, y, z - nz * 0.5), (x + nx * 0.5, y, z + nz * 0.5), (x + nx, y + 0.4, z + nz), (x + nx, y + 2.4, z + nz)]
    fs = [(i * 6 + j, (i + 1) * 6 + j, (i + 1) * 6 + j + 1, i * 6 + j + 1) for i in range(len(fila) - 1) for j in range(5)]
    x0, x1 = fila[0][0], fila[-1][0]
    p.malha(vs, fs, m, liso=True, t=lambda x, yy, z: (x - x0) / (x1 - x0))
    return p
