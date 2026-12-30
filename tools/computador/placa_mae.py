# Placa-mãe Gigabyte B550M AORUS ELITE, com o processador, os dois SSDs e os cabos. As posições foram medidas na foto oficial de
# frente (P recebe os pontos dela) e os detalhes, na foto em ângulo.
from base import *

# A placa em pé: u da traseira para a frente, v de cima para baixo, h para fora dela (em direção à porta).
MX, MZ, MY = -226.5, 413.0, 70.9
PCB = mat("placa preta", 0.0085, 0.40)
TRILHA = mat("trilha", 0.024, 0.34)
FAIXA = mat("faixa cinza", 0.105, 0.48)
SERIGRAFIA = mat("serigrafia", 0.34, 0.55)
CAPA = mat("capa da entrada", 0.050, 0.42, 0.55)
CAPA2 = mat("capa escura", 0.020, 0.45)
LARANJA = mat("linha laranja", (0.85, 0.16, 0.015), 0.45)
CHIP = mat("chip", 0.012, 0.35)
BOBINA = mat("bobina", 0.085, 0.42, 0.35)
CAPAC = mat("capacitor", 0.45, 0.3, 0.9)
ESTANHO = mat("estanho", 0.36, 0.34, 0.85)
CERAMICA = mat("ceramica", (0.17, 0.115, 0.07), 0.55)
RESISTOR = mat("resistor", 0.010, 0.35)
CABO = mat("cabo preto", 0.013, 0.55)
ENCAIXE = mat("encaixe", 0.012, 0.42)
POCO = mat("fundo de encaixe", 0.003, 0.8)
TRAVA = mat("trava do encaixe", 0.020, 0.50)
CONTATO = mat("contato dourado", (0.42, 0.27, 0.085), 0.35, 0.9, padrao=ALETA)


def P(x, y):
    """Da foto oficial para milímetros, a partir do canto de cima da traseira."""
    return (x - 62) / 882 * 244, (y - 45) / 887 * 244


def lugar(u, v, h=0.0):
    return na_porta(MX + u, MY - h, MZ - v)


def no(x, y, h=0.0):
    return lugar(*P(x, y), h)


# Os quatro encaixes de memória na foto oficial: a 8,89 mm (0,35 polegada) um do outro, já descontada a altura deles, e o meio na vertical.
MEMORIA = (705.4, 737.5, 769.7, 801.8), 343.8
ASSENTO = 2.9  # da placa-mãe até a borda dos contatos do pente encaixado


ALTO_SOQUETE = 3.7  # da placa até onde o processador apoia
SOQUETE = (MX + P(497, 0)[0], MZ - P(0, 343)[1])  # x e z do meio do processador


class Placa:
    """As ferramentas de desenhar em cima de um dos lados da placa."""

    def __init__(self, p, onde):
        self.p, self.onde, self.ocupado = p, onde, []

    def bloco(self, x0, y0, x1, y1, alto, m, r=0.3, h=0.0, guarda=True):
        (a, b), (c, d) = P(x0, y0), P(x1, y1)
        self.p.caixa((0, 0, 0), (abs(c - a), abs(d - b), alto), m, r, giro=self.onde((x0 + x1) / 2, (y0 + y1) / 2, h + alto / 2))
        if guarda:
            self.ocupado.append((min(x0, x1) - 3, min(y0, y1) - 3, max(x0, x1) + 3, max(y0, y1) + 3))

    def livre(self, x, y, f=5):
        return all(not (a - f < x < c + f and b - f < y < d + f) for a, b, c, d in self.ocupado)

    def plano(self, pts, m, h=0.03):
        """Um desenho pintado, sem espessura."""
        M, o = self.onde(0, 0, h), P(0, 0)
        self.p.chapa([(P(x, y)[0] - o[0], o[1] - P(x, y)[1]) for x, y in pts], [], 0.01, m, mx=M, so_topo=True)

    def fio(self, pts, w, m=TRILHA, h=0.03, lado=0.0):
        """Uma linha com cantos: a trilha de cobre embaixo do verniz. `lado` a afasta em paralelo."""
        o = P(0, 0)
        q = [Vector((P(x, y)[0] - o[0], o[1] - P(x, y)[1])) for x, y in pts]
        vs = []
        for i, a in enumerate(q):
            u = (a - q[i - 1]).normalized() if i else None
            v = (q[i + 1] - a).normalized() if i + 1 < len(q) else None
            nu, nv = (Vector((-k.y, k.x)) if k else None for k in (u, v))
            m_ = (nu + nv) if nu and nv else (nu or nv)
            m_ = m_ / m_.dot(nu or nv)
            vs += [(*(a + m_ * (lado - w / 2)), 0), (*(a + m_ * (lado + w / 2)), 0)]
        self.p.malha(vs, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(len(q) - 1)], m, mx=self.onde(0, 0, h))

    def feixe(self, pts, n, passo=0.62, w=0.24):
        for i in range(n):
            self.fio(pts, w, lado=(i - (n - 1) / 2) * passo)

    def via(self, x, y, r=0.32):
        M = self.onde(x, y, 0.045)
        self.p.malha([(r * cos(TAU * i / 6), r * sin(TAU * i / 6), 0) for i in range(6)], [tuple(range(6))], ESTANHO, mx=M)

    def smd(self, x, y, em_pe=False, tipo=0, k=1.0):
        """Resistor (0) ou capacitor cerâmico (1), com as pontas de estanho."""
        G = self.onde(x, y, 0) @ (rot(90, "Z") if em_pe else Matrix.Identity(4))
        c, l, a = 1.7 * k, 0.86 * k, (0.42 if tipo == 0 else 0.8) * k
        self.p.caixa((0, 0, 0), (c * 0.62, l, a), RESISTOR if tipo == 0 else CERAMICA, 0, giro=G @ mover(z=a / 2))
        for s in (-1, 1):
            self.p.caixa((0, 0, 0), (c * 0.2, l * 1.02, a * 1.02), ESTANHO, 0, giro=G @ mover(s * c * 0.4, 0, a / 2))

    def campo(self, x0, y0, x1, y1, passo_x=9.0, passo_y=6.0, em_pe=False, cheio=0.78, r=random.Random(3)):
        """Um trecho cheio de componentes pequenos, alinhados como na placa de verdade."""
        y = y0
        while y <= y1:
            x, tipo = x0, r.random() < 0.45
            while x <= x1:
                if r.random() < cheio and self.livre(x, y):
                    self.smd(x, y, em_pe, tipo if r.random() < 0.85 else not tipo, r.choice((0.85, 1.0, 1.0)))
                x += passo_x
            y += passo_y

    def pernas(self, x, y, lx, ly, n, fora=0.9, lados=2):
        """Os pinos de um chip: `n` por lado, em dois lados ou nos quatro."""
        G = self.onde(x, y, 0)
        for g in range(lados):
            a, b = (lx, ly) if g < 2 else (ly, lx)
            H = G @ rot((0, 180, 90, 270)[g], "Z")
            for i in range(n):
                self.p.caixa((0, 0, 0), (min(a / n * 0.45, 0.6), fora, 0.3), ESTANHO, 0, giro=H @ mover((i - (n - 1) / 2) * a / n, b / 2 + fora / 2 - 0.05, 0.25))

    def chip(self, x, y, lx, ly, alto=1.3, pinos=0, lados=2, texto=None, deitado=True):
        """lx e ly em mm."""
        G = self.onde(x, y, alto / 2 + 0.1)
        self.p.caixa((0, 0, 0), (lx, ly, alto), CHIP, 0.12, giro=G)
        if pinos:
            self.pernas(x, y, lx * 0.94, ly, pinos, lados=lados)
        self.p.torno([(0.35, 0), (0, 0)], TRILHA, mx=self.onde(x, y, alto + 0.12) @ mover(-lx / 2 + 0.9, -ly / 2 + 0.9), lados=10)
        if texto:
            self.p.texto(texto, min(ly * 0.26, 2.6), TRILHA if len(texto) > 6 else SERIGRAFIA, self.onde(x, y, alto + 0.12))
        d = 882 / 244
        self.ocupado.append((x - lx * d / 2 - 4, y - ly * d / 2 - 4, x + lx * d / 2 + 4, y + ly * d / 2 + 4))

    def solido(self, x, y, r=3.3, alto=6.6):
        """Capacitor sólido: a lata de alumínio, com a meia-lua preta da marcação."""
        c = tuple(self.onde(x, y).translation)
        self.p.caixa((0, 0, 0), (r * 2.05, r * 2.05, 0.9), PLAST2, 0.3, giro=self.onde(x, y, 0.45))
        self.p.cil(tuple(self.onde(x, y, 0.9).translation), r, alto, CAPAC, eixo="-y", lados=26, chanfro=0.5)
        k = r * 0.80
        a = [rad(200 + 140 * i / 9) for i in range(10)]
        self.p.malha([(k * cos(t), k * sin(t), 0) for t in a], [tuple(range(10))], PLAST2, mx=self.onde(x, y, 0.93 + alto))
        for i in range(2):
            self.p.caixa((0, 0, 0), (r * 0.9, 0.28, 0.02), PLAST2, 0, giro=self.onde(x, y, 0.94 + alto) @ mover(0, r * (0.42 - 0.34 * i)))
        self.ocupado.append((x - r * 3.7, y - r * 3.7, x + r * 3.7, y + r * 3.7))

    def bobina(self, x, y, l=9.6):
        G = self.onde(x, y, 0)
        self.p.caixa((0, 0, 0), (l, l, 7.6), BOBINA, 1.0, giro=G @ mover(z=4.0))
        self.p.caixa((0, 0, 0), (l * 0.94, l * 0.94, 0.4), ESTANHO, 0, giro=G @ mover(z=0.2))
        self.p.texto("R22", 2.1, PLAST2, G @ mover(z=7.83))
        self.ocupado.append((x - 21, y - 21, x + 21, y + 21))

    def pinos(self, x, y, colunas, linhas=2, m=ENCAIXE, falta=(), borda=False):
        """Um conector de pinos dourados, passo de 2,54 mm."""
        G, L, A = self.onde(x, y, 0), colunas * 2.54, linhas * 2.54
        self.p.caixa((0, 0, 0), (L, A, 2.5), m, 0.25, giro=G @ mover(z=1.25))
        if borda:
            self.p.chapa(ret(-L / 2 - 1.6, -A / 2 - 1.4, L / 2 + 1.6, A / 2 + 1.4, 0.4), [ret(-L / 2 - 0.4, -A / 2 - 0.3, L / 2 + 0.4, A / 2 + 0.3)], 8.4, m, mx=G)
        for i in range(colunas):
            for j in range(linhas):
                if (i, j) not in falta:
                    self.p.caixa((0, 0, 0), (0.64, 0.64, 5.8), OURO, 0, giro=G @ mover((i - (colunas - 1) / 2) * 2.54, (j - (linhas - 1) / 2) * 2.54, 5.3))
        d = 882 / 244
        self.ocupado.append((x - L * d / 2 - 5, y - A * d / 2 - 5, x + L * d / 2 + 5, y + A * d / 2 + 5))

    def energia(self, x, y, colunas, linhas):
        """Conector de força, com um poço quadrado por pino e a trava."""
        G, passo = self.onde(x, y, 0), 4.2
        L, A = colunas * passo + 1.4, linhas * passo + 1.4
        celas = [ret((i - (colunas - 1) / 2) * passo - 1.75, (j - (linhas - 1) / 2) * passo - 1.75, (i - (colunas - 1) / 2) * passo + 1.75, (j - (linhas - 1) / 2) * passo + 1.75, 0.5) for i in range(colunas) for j in range(linhas)]
        self.p.chapa(ret(-L / 2, -A / 2, L / 2, A / 2, 0.6), celas, 8.6, ENCAIXE, mx=G @ mover(z=4.2))
        self.p.caixa((0, 0, 0), (L, A, 4.4), ENCAIXE, 0.3, giro=G @ mover(z=2.2))
        for i in range(colunas):
            for j in range(linhas):
                self.p.caixa((0, 0, 0), (1.0, 1.0, 5.2), OURO, 0, giro=G @ mover((i - (colunas - 1) / 2) * passo, (j - (linhas - 1) / 2) * passo, 6.8))
        lado = (0, A / 2 + 0.8) if colunas > linhas else (L / 2 + 0.8, 0)
        self.p.caixa((0, 0, 0), (5.4, 1.6, 7) if colunas > linhas else (1.6, 5.4, 7), ENCAIXE, 0.3, giro=G @ mover(lado[0], lado[1], 8.6))
        d = 882 / 244
        self.ocupado.append((x - L * d / 2 - 6, y - A * d / 2 - 6, x + L * d / 2 + 6, y + A * d / 2 + 6))

    def escrito(self, s, x, y, alto, m=SERIGRAFIA, giro=0, fonte="segoeuib.ttf", h=0.05, **k):
        self.p.texto(s, alto, m, self.onde(x, y, h) @ rot(giro, "Z"), fonte=fonte, esp=0.01, **k)

    def fixacao(self, x, y, frente=True):
        """O furo do parafuso, com as oito pétalas de estanho em volta."""
        G = self.onde(x, y, 0.04)
        for i in range(8):
            self.p.chapa([(2.3, -0.55), (4.5, -1.05), (4.7, 0), (4.5, 1.05), (2.3, 0.55)], [], 0.05, ESTANHO, mx=G @ rot(45 * i + 22.5, "Z"), so_topo=True)
        if frente:
            self.p.cil(tuple(self.onde(x, y, 0.1).translation), 3.3, 1.9, ACO_CLARO, eixo="-y", lados=22)
            for g in (0, 90):
                self.p.caixa((0, 0, 0), (3.4, 0.7, 0.1), PLAST2, 0, giro=self.onde(x, y, 2.02) @ rot(g + 20, "Z"))
        self.ocupado.append((x - 18, y - 18, x + 18, y + 18))


def fita(x0, y0, x1, y1, w):
    d = Vector((x1 - x0, y1 - y0)).normalized() * w / 2
    e = Vector((x1 - x0, y1 - y0)).normalized() * w * 0.75
    return [(x0 - d.y, y0 + d.x), (x1 - d.y - e.x, y1 + d.x - e.y), (x1 + d.y, y1 - d.x), (x0 + d.y + e.x, y0 - d.x + e.y)]


FUROS = ((178, 70), (656, 70), (921, 70), (95, 640), (656, 640), (921, 640), (95, 808), (656, 880))


def soquete(p, k):
    """O soquete AM4 vazio, medido nas fotos: x para as memórias, y para cima, z para fora da placa.

    São 1.331 furos, um por milímetro, com o vão do meio, os quatro cantos cortados e as quatro marcas sem furo. À direita fica a caixa
    da trava, mais alta; embaixo, a alavanca, que passa do soquete.
    """
    C = na_porta(SOQUETE[0], MY, SOQUETE[1])
    base = mat("soquete", (0.060, 0.062, 0.068), 0.52)
    furado = mat("furos do soquete", (0.074, 0.077, 0.085), 0.50, padrao=FURO_PINO)
    vao = ret(-5.9, -5.9, 5.9, 5.9)
    p.chapa(ret(-20.4, -21.9, 20.4, 21.8, 0.5), [ret(-6.3, -6.3, 6.3, 6.3)], 2.5, base, mx=C @ mover(z=0.35))
    corpo = [(-20.1, -21.3), (-9.9, -21.3), (-9.9, -20.7), (-8.1, -20.7), (-8.1, -21.3), (20.4, -21.3), (20.4, 21.3), (-18.6, 21.3), (-20.1, 19.8)]
    p.chapa(corpo, [vao], ALTO_SOQUETE - 2.95, base, mx=C @ mover(z=2.95))
    grade = [(-17.6, -19.5), (17.6, -19.5), (19.5, -17.6), (19.5, 17.6), (17.6, 19.5), (-16.9, 19.5), (-19.5, 16.9), (-19.5, -17.6)]
    p.chapa(grade, [vao], 0.02, furado, mx=C @ mover(z=ALTO_SOQUETE + 0.02), so_topo=True, uv=lambda x, y, z: (x, y))
    for x, y in ((3.5, -10), (4.5, 10), (-3.5, -10), (-3.5, 10)):
        p.caixa((0, 0, 0), (2.0, 0.9, 0.14), base, 0, giro=C @ mover(x, y, ALTO_SOQUETE + 0.05))
    # Os rasgos compridos das bordas e a marca do pino A1.
    for x0, x1 in ((-18.1, -11.2), (7.0, 17.3)):
        for y in (-20.5, 20.6):
            p.caixa((0, 0, 0), (x1 - x0, 0.75, 0.06), POCO, 0, giro=C @ mover((x0 + x1) / 2, y, ALTO_SOQUETE + 0.02))
    p.malha([(-19.6, 17.4, 0), (-19.6, 20.6, 0), (-16.4, 20.6, 0)], [(0, 2, 1)], mat("marca do soquete", 0.19, 0.5), mx=C @ mover(z=ALTO_SOQUETE + 0.05))
    # O vão do meio, com os capacitores da placa.
    for i in range(8):
        for j in range(5):
            if (i * 7 + j * 5) % 11:
                k.smd(497 + (i - 3.5) * 1.3 * 3.615, 343 + (j - 2) * 2.2 * 3.635, True, 1, 0.98)
    # A caixa da trava: os dentes do lado de dentro, os três rasgos de fora e o nome em relevo.
    caixa = [(20.4, -24.6), (29.4, -24.6), (30.3, -23.7), (30.3, 21.8), (20.4, 21.8)]
    p.chapa(caixa, [], ALTO_SOQUETE + 1.2 - 0.35, base, mx=C @ mover(z=0.35))
    T = C @ mover(z=ALTO_SOQUETE + 1.2)
    for y in (16.0, 9.0, -1.8, -9.4, -17.4):
        p.caixa((0, 0, 0), (1.5, 1.6, 1.6), POCO, 0, giro=T @ mover(20.9, y, -0.78))
    for y in (14.3, 0.3, -14.0):
        p.caixa((0, 0, 0), (1.1, 3.7, 0.06), POCO, 0, giro=T @ mover(27.9, y, 0.01))
        p.caixa((0, 0, 0), (1.4, 5.0, 1.6), base, 0.3, giro=T @ mover(30.3, y, -1.4))
    relevo = mat("relevo do soquete", (0.135, 0.140, 0.155), 0.45)
    p.texto("SOCKET  AM4", 2.3, relevo, T @ mover(24.2, 0.6, 0.02) @ rot(-90, "Z"), fonte="bahnschrift.ttf", esp=0.04)
    p.chapa(ret(21.8, -22.9, 23.4, -20.9, 0.2), [ret(22.15, -22.55, 23.05, -21.6)], 0.05, relevo, mx=T, so_topo=True)
    # A alavanca de metal, presa pela trava da base.
    p.tubo([tuple(C @ Vector(v)) for v in ((27.6, -20.4, 4.0), (27.0, -22.4, 4.4), (24.6, -23.4, 4.1), (18.0, -23.4, 3.3), (-6.8, -23.4, 3.1), (-12.6, -23.8, 3.1), (-26.6, -23.8, 3.1))], 0.8, ACO_CLARO, lados=12, passos=6)
    p.caixa((0, 0, 0), (2.4, 3.6, 0.8), base, 0.2, giro=C @ mover(-9.0, -22.7, 4.35))
    p.caixa((0, 0, 0), (2.4, 0.7, 2.6), base, 0.2, giro=C @ mover(-9.0, -24.7, 3.4))
    k.ocupado.append((400, 262, 612, 438))


def frente_da_placa(p):
    k = Placa(p, no)
    r = random.Random(4)
    # As faixas cinza na diagonal, com o AORUS vazado na maior.
    k.plano([(408, 698), (464, 698), (556, 576), (560, 548), (598, 498), (604, 506), (690, 392), (690, 342), (642, 404), (634, 398), (566, 486), (556, 482), (500, 556), (498, 574)], FAIXA)
    for a in ((236, 692, 322, 578, 5), (326, 698, 352, 664, 8), (356, 660, 374, 636, 6), (302, 640, 336, 596, 3), (470, 564, 546, 464, 4), (470, 700, 508, 650, 5), (578, 470, 640, 388, 8), (612, 474, 690, 372, 9), (612, 524, 640, 488, 7), (636, 246, 664, 208, 6), (608, 250, 628, 224, 4), (640, 312, 690, 246, 8), (652, 338, 690, 288, 5), (628, 566, 690, 484, 6), (636, 594, 690, 524, 3), (204, 926, 252, 862, 9), (290, 852, 420, 706, 6), (342, 856, 376, 812, 8), (392, 806, 470, 734, 4), (468, 838, 506, 788, 5), (520, 760, 560, 706, 6), (812, 220, 838, 184, 7), (896, 96, 936, 50, 8), (820, 150, 870, 84, 5), (700, 706, 730, 668, 6), (740, 664, 762, 634, 4)):
        k.plano(fita(*a), FAIXA)
    p.marca("aorus", 23, PCB, no(484, 632, 0.06) @ rot(53, "Z"), esp=0.01)

    # Trilhas: os feixes que saem do processador, do chipset e dos encaixes, sempre em 45 graus.
    for pts, n in (
        ([(600, 285), (640, 285), (702, 222)], 18), ([(600, 332), (702, 332)], 24), ([(600, 392), (636, 392), (702, 460)], 18), ([(566, 434), (600, 470), (640, 508), (702, 566)], 20),
        ([(440, 434), (440, 482), (366, 560), (366, 700)], 22), ([(520, 434), (520, 470), (540, 492), (540, 600)], 14), ([(480, 262), (480, 214), (560, 134), (690, 134)], 20),
        ([(420, 262), (420, 222), (350, 150)], 12), ([(414, 300), (372, 300), (346, 326), (346, 430), (292, 486), (292, 540)], 16), ([(546, 728), (546, 760), (592, 806), (680, 806)], 12),
        ([(808, 748), (868, 748)], 10), ([(808, 792), (838, 822), (868, 852)], 10), ([(742, 712), (742, 664), (690, 612), (650, 612)], 14), ([(790, 712), (790, 640), (830, 600), (830, 440)], 10),
        ([(150, 790), (150, 706), (112, 668), (70, 668)], 7), ([(180, 830), (206, 830)], 5), ([(238, 884), (640, 884)], 5), ([(676, 760), (640, 760), (600, 720)], 9), ([(560, 624), (470, 624), (436, 658), (436, 700)], 8),
        ([(858, 484), (858, 690)], 7), ([(830, 236), (858, 264), (858, 430)], 8), ([(640, 872), (676, 838)], 6), ([(300, 728), (300, 760), (340, 800), (340, 850)], 9), ([(216, 640), (216, 690)], 8), ([(900, 440), (930, 470), (930, 600)], 5),
        ([(500, 84), (560, 84), (586, 110), (690, 110)], 7), ([(66, 700), (90, 724), (90, 780)], 5), ([(640, 150), (668, 178), (668, 240)], 6),
    ):
        k.feixe(pts, n)
    # O fio dourado que separa a parte do áudio.
    k.fio([(64, 786), (176, 786), (204, 814), (204, 928)], 0.7, mat("guarda do audio", (0.20, 0.15, 0.05), 0.4, 0.5), h=0.04)

    # Capa da entrada traseira e o dissipador com a águia.
    def capa(pts, alto, m, h=0.0):
        p.chapa([(MX + P(x, y)[0], MZ - P(x, y)[1]) for x, y in pts], [], alto, m, mx=na_porta(0, MY - h, 0))
    capa([(54, 48), (108, 48), (146, 112), (146, 122), (80, 122), (80, 412), (162, 524), (136, 560), (136, 624), (54, 624)], 38, CAPA2)
    capa([(78, 118), (238, 118), (216, 440), (206, 524), (160, 524), (78, 412)], 35, CAPA)
    capa([(238, 118), (276, 118), (278, 170), (240, 455), (253, 524), (206, 524), (216, 440)], 29, CAPA)
    for i in range(12):
        x0, y0 = 58, 440 + i * 15
        k.fio([(x0, y0 + 14), (x0 + 24 + min(i, 4) * 10, y0 + 14 - 24 - min(i, 4) * 10)], 0.9, PLAST, h=38.05)
    p.marca("aguia", 33, mat("aguia da capa", 0.42, 0.4), no(168, 262, 35.05))
    k.fio([(101, 158), (101, 424), (156, 522)], 1.7, LARANJA, h=35.05)
    k.fio([(114, 440), (163, 523)], 1.1, LARANJA, h=35.05)
    k.ocupado += [(40, 40, 150, 630), (70, 110, 282, 530)]

    # Força: as oito bobinas em L, os capacitores ao lado e a fileira de chaves.
    for x, y in ((303, 113), (374, 113), (444, 113), (303, 158), (303, 203), (303, 248), (303, 293), (303, 338)):
        k.bobina(x, y)
    for x, y in ((340, 122), (410, 122), (480, 122), (341, 178), (341, 206), (341, 235), (341, 263), (341, 292), (341, 320), (838, 108), (838, 136), (838, 278), (838, 308), (838, 345), (838, 413), (882, 709), (884, 776), (543, 906), (226, 750), (252, 750)):
        k.solido(x, y)
    for x, y in ((80, 843), (108, 843), (80, 877), (108, 877)):
        p.cil(tuple(no(x, y, 0.2).translation), 3.1, 7.4, mat("capacitor de audio", (0.62, 0.46, 0.17), 0.32, 0.8), eixo="-y", lados=26, chanfro=0.4)
        p.cil(tuple(no(x, y, 7.6).translation), 2.6, 0.12, ACO_CLARO, eixo="-y", lados=22, chanfro=0)
        k.ocupado.append((x - 13, y - 13, x + 13, y + 13))
    for i in range(3):
        for j in range(2):
            k.chip(292 + i * 71 + j * 22, 84, 4.6, 4.2, 1.0)
    for i in range(5):
        k.chip(270, 160 + i * 45, 4.2, 4.8, 1.0)

    # Energia: 8 pinos em cima, 24 na borda da frente.
    k.energia(235, 81, 4, 2)
    k.energia(915, 326, 2, 12)

    # Encaixes de memória: o corpo com a fenda e a chaveta, os contatos e, em cada ponta, a torre com a trava fechada.
    for x in MEMORIA[0]:
        G = no(x, MEMORIA[1], 0)
        p.chapa(ret(-3.0, -68, 3.0, 68, 0.5), [ret(-1.0, -66.9, 1.0, -6.3), ret(-1.0, -4.9, 1.0, 66.9)], 7.0, ENCAIXE, mx=G)
        p.caixa((0, 0, 0), (2.0, 134, 0.2), POCO, 0, giro=G @ mover(z=1.0))
        for s in (-1, 1):
            p.chapa(ret(-65, -1.5, 65, 1.5), [], 0.02, CONTATO, mx=G @ mover(s * 0.95, 0, 4.6) @ rot(90, "Z") @ rot(s * 90, "X"), so_topo=True, uv=lambda a, b, c: (a * 2.1 / 0.85, b))
            p.chapa(ret(-65, -0.4, 65, 0.4), [], 0.02, mat("nervura do encaixe", 0.040, 0.45, padrao=ALETA), mx=G @ mover(s * 1.9, 0, 7.02) @ rot(90, "Z"), so_topo=True, uv=lambda a, b, c: (a * 2.1 / 0.85, b))
            V = G @ rot(90 - 90 * s, "Z")  # y para a ponta
            p.caixa((0, 0, 0), (6.2, 5.6, 7.0), ENCAIXE, 0.5, giro=V @ mover(0, 70.2, 3.5))
            for q in (-1, 1):
                p.caixa((0, 0, 0), (1.7, 4.4, 8.6), ENCAIXE, 0.4, giro=V @ mover(q * 2.2, 69.6, 10.8))
            # A trava: o braço entre as paredes, o gancho no recorte do pente e a aba serrilhada de apertar.
            p.chapa([(66.9, 5.0), (70.6, 5.0), (71.4, 15.0), (73.2, 19.0), (73.2, 20.6), (72.2, 21.3), (67.4, 21.3), (66.9, 20.4)], [], 2.5, TRAVA, mx=V @ quadro((-1.25, 0, 0), (0, 1, 0), (1, 0, 0)))
            p.caixa((0, 0, 0), (1.2, 2.6, 2.4), TRAVA, 0.3, giro=V @ mover(0, 66.2, 11.8))
            p.caixa((0, 0, 0), (6.2, 5.8, 3.4), TRAVA, 0.6, giro=V @ mover(0, 70.2, 19.4))
            for i in range(4):
                p.caixa((0, 0, 0), (5.6, 0.7, 0.5), TRAVA, 0.15, giro=V @ mover(0, 68.3 + i * 1.25, 21.25))
        k.ocupado.append((x - 14, 56, x + 14, 620))

    # Encaixes de expansão: o reforçado da placa de vídeo, o pequeno e o de baixo.
    def pcie(x0, x1, y, corte, m, reforco=False):
        a, b = P(x0, y)[0], P(x1, y)[0]
        G, L = lugar((a + b) / 2, P(0, y)[1], 0), b - a
        c = -L / 2 + corte
        if reforco:
            p.chapa(ret(-L / 2 - 1.2, -4.6, L / 2 + 1.2, 4.6, 0.8), [ret(-L / 2 + 0.6, -2.7, L / 2 - 0.6, 2.7, 0.3)], 11.4, PRATA, mx=G)
        p.chapa(ret(-L / 2, -3.6 if not reforco else -2.9, L / 2, 3.6 if not reforco else 2.9, 0.4), [ret(-L / 2 + 1.4, -0.95, c - 0.9, 0.95), ret(c + 0.9, -0.95, L / 2 - 1.4, 0.95)], 11.0, m, mx=G)
        p.caixa((0, 0, 0), (L - 3, 1.8, 0.2), POCO, 0, giro=G @ mover(z=1.6))
        for s in (-1, 1):
            p.chapa(ret(-L / 2 + 1.6, -2.4, L / 2 - 1.6, 2.4), [], 0.02, CONTATO, mx=G @ mover(0, s * 0.9, 7.4) @ rot(s * 90, "X"), so_topo=True)
        k.ocupado.append((x0 - 6, y - 20, x1 + 6, y + 20))
    pcie(212, 538, 714, 12.4, ENCAIXE, True)
    pcie(217, 305, 785, 12.4, ENCAIXE)
    pcie(217, 540, 860, 12.4, ENCAIXE)
    for y in (714, 860):
        # A trava da ponta, com a orelha de apertar.
        G = no(568, y, 0)
        p.caixa((0, 0, 0), (9, 7.6, 9), PLAST, 0.8, giro=G @ mover(-3, 0, 4.6))
        p.caixa((0, 0, 0), (9, 5.4, 3), PLAST, 0.8, giro=G @ mover(3.4, 0, 10.4) @ rot(-26, "Y"))
        k.ocupado.append((540, y - 18, 600, y + 18))

    # Os dois encaixes de SSD: o conector na direita, a carcaça de metal no de cima e os parafusos de apoio.
    for x, y, m in ((580, 642, PRATA), (610, 786, mat("capa do m2", 0.10, 0.4, 0.6))):
        G = no(x, y, 0)
        p.caixa((0, 0, 0), (5.6, 23, 4.0), ENCAIXE, 0.4, giro=G @ mover(-1.2, 0, 2.1))
        p.caixa((0, 0, 0), (3.6, 21, 0.3), CONTATO, 0, giro=G @ mover(-3.4, 0, 4.0))
        p.chapa([(0.4, -12), (4.4, -12), (4.4, -7), (3.2, -5.6), (3.2, 5.6), (4.4, 7), (4.4, 12), (0.4, 12)], [], 4.8, m, mx=G)
        k.ocupado.append((x - 22, y - 46, x + 20, y + 46))
    for x, y, alto in ((184, 640, 1.0), (290, 640, 3.0), (360, 640, 1.0), (430, 640, 1.0), (325, 784, 3.0), (397, 786, 1.0), (462, 784, 1.0)):
        p.torno([(1.3, 0), (1.3, alto), (3.0, alto), (3.4, alto - 0.3), (3.4, 0)][::-1], ACO_CLARO, mx=no(x, y, 0.05), lados=24)
        k.ocupado.append((x - 13, y - 13, x + 13, y + 13))
    for s, x, y in (("80", 306, 640), ("60", 376, 640), ("42", 446, 640), ("80", 341, 784), ("60", 413, 786), ("42", 478, 784)):
        k.escrito(s, x + 4, y, 1.5, giro=90)

    # Chipset, bateria e os chips com nome.
    G = no(743, 775, 0)
    p.chapa([(-18, -15.2), (-15.6, -17.4), (15.6, -17.4), (18, -15.2), (18, 15.2), (15.6, 17.4), (-15.6, 17.4), (-18, 15.2)], [], 8.6, mat("dissipador do chipset", 0.026, 0.38, 0.6), mx=G)
    p.marca("aorus", 27, SERIGRAFIA, G @ mover(z=8.65))
    for x, y in ((695, 700), (800, 850)):
        p.cil(tuple(no(x, y, 0).translation), 3.4, 6.5, PLAST2, eixo="-y", lados=22, chanfro=0.8)
        p.cil(tuple(no(x, y, 6.5).translation), 1.6, 0.6, ACO_CLARO, eixo="-y", lados=14)
    k.ocupado.append((674, 706, 812, 844))
    p.cil(tuple(no(881, 463).translation), 11.6, 3.0, PLAST, eixo="-y", lados=44, chanfro=0.5)
    p.cil(tuple(no(881, 463, 1.4).translation), 10, 3.2, mat("moeda", 0.36, 0.36, 0.5), eixo="-y", lados=44, chanfro=0.5)
    k.escrito("CR2032", 881, 456, 2.2, CHIP, h=4.62)
    k.escrito("3V  +", 881, 470, 1.8, CHIP, h=4.62)
    k.ocupado.append((838, 418, 926, 508))
    k.chip(465, 827, 12, 12, 1.4, 16, 4, "iTE")
    k.chip(147, 853, 9.6, 9.6, 1.4, 12, 4, "Realtek")
    k.chip(398, 571, 9.4, 7.6, 1.8, 4, 2, "BIOS")
    k.chip(330, 575, 6, 6, 1.0, 8, 4)
    k.chip(535, 92, 7, 7, 1.0, 10, 4)
    k.chip(268, 564, 7.6, 5, 1.5, 4)
    k.chip(118, 728, 6, 6, 1.0, 8, 4)
    for x, y, a, b in ((872, 180, 6.4, 5), (902, 196, 5, 6.4), (866, 236, 6, 6), (842, 246, 9, 9), (870, 520, 6, 6), (870, 560, 6, 6), (870, 600, 6, 6), (900, 540, 5, 4), (905, 690, 6, 5), (700, 655, 7.6, 5), (760, 650, 6, 5), (520, 584, 3.6, 3.6), (820, 888, 5, 4)):
        k.chip(x, y, a, b, 1.2, 4 if a > 5 else 3)
    # Cristais e o botão de gravar a BIOS sem processador.
    for x, y in ((156, 725), (430, 760)):
        p.chapa(ret(-1.9, -4.6, 1.9, 4.6, 1.8), [], 3.0, ACO_CLARO, mx=no(x, y, 0.1))
        k.ocupado.append((x - 10, y - 20, x + 10, y + 20))
    p.caixa((0, 0, 0), (4.6, 4.6, 3), ACO_CLARO, 0.3, giro=no(851, 903, 1.5))
    p.cil(tuple(no(851, 903, 3).translation), 1.5, 1.6, mat("botao branco", 0.6, 0.5), eixo="-y", lados=18)
    k.ocupado.append((838, 890, 864, 916))

    # Conectores da borda de baixo e os de ventoinha.
    branco = mat("encaixe branco", 0.42, 0.5)
    k.pinos(147, 906, 5, 2, branco, falta={(3, 0)})
    k.pinos(252, 910, 4, 1)
    k.pinos(302, 910, 4, 1, falta={(2, 0)})
    k.pinos(352, 907, 6, 2, falta={(5, 0)})
    k.pinos(411, 907, 5, 2, falta={(4, 1)})
    k.pinos(502, 906, 5, 2, branco, falta={(4, 1)})
    k.pinos(608, 902, 10, 2, borda=True, falta={(0, 0)})
    k.pinos(717, 910, 10, 2, branco, falta={(9, 0)})
    k.pinos(797, 910, 4, 1)
    k.pinos(612, 90, 4, 1, branco)
    k.pinos(560, 60, 4, 1)
    k.pinos(916, 176, 4, 1)
    k.pinos(916, 208, 4, 1, falta={(2, 0)})
    k.pinos(238, 566, 4, 1)
    k.pinos(724, 868, 2, 1)
    # Os quatro SATA, deitados na borda.
    for y in (740, 845, 875, 905):
        G = no(900, y, 0)
        p.chapa(ret(-8.4, -3.7, 8.4, 3.7, 0.6), [[(-6.4, -1.4), (6.4, -1.4), (6.4, 1.2), (4.9, 1.2), (4.9, 0.1), (-6.4, 0.1)]], 8.8, ENCAIXE, mx=G)
        p.caixa((0, 0, 0), (13.4, 2.8, 0.2), POCO, 0, giro=G @ mover(z=2))
        k.ocupado.append((866, y - 16, 934, y + 16))
    p.chapa(ret(-2.6, -9.4, 2.6, 9.4, 0.3), [], 0.12, mat("papel", 0.48, 0.6), mx=no(848, 752, 0.02), so_topo=True)
    for i in range(14):
        p.caixa((0, 0, 0), (3.6, r.choice((0.3, 0.5, 0.7)), 0.02), PLAST2, 0, giro=no(848, 726 + i * 3.8, 0.16))
    k.ocupado += [(836, 716, 860, 790)]
    soquete(p, k)
    for x, y in FUROS:
        k.fixacao(x, y)
    for sx in (-1, 1):
        for sy in (-1, 1):
            k.ocupado.append((497 + sx * 98 - 22, 343 + sy * 165 - 22, 497 + sx * 98 + 22, 343 + sy * 165 + 22))

    # Os componentes miúdos, em fileiras, onde eles ficam na placa de verdade.
    for c in ((286, 66, 486, 74, 8, 6), (506, 60, 600, 124, 9, 7), (216, 530, 320, 596, 9, 7), (350, 540, 450, 606, 9, 7), (296, 545, 316, 600, 8, 7),
              (570, 560, 640, 598, 9, 7), (620, 600, 648, 690, 9, 7), (660, 620, 830, 700, 9, 7), (856, 118, 934, 262, 8, 6.5), (824, 160, 834, 232, 8, 7), (856, 510, 934, 690, 8, 7), (816, 700, 866, 900, 9, 7), (70, 700, 200, 780, 9, 7),
              (120, 806, 200, 892, 8, 7), (410, 742, 596, 846, 9, 7), (320, 808, 420, 840, 9, 7), (230, 880, 640, 892, 7.5, 6), (650, 860, 850, 894, 8, 7), (170, 655, 206, 700, 8, 7), (232, 694, 540, 696, 9, 7), (640, 440, 690, 460, 9, 7), (884, 512, 934, 540, 8, 7),
              (100, 660, 176, 700, 9, 7)):
        k.campo(*c)
    for x in range(224, 536, 9):
        k.smd(x, 688, True, 1, 0.8)
    # Em volta do soquete, cada grupo no lugar em que aparece na foto oficial.
    for x0, y0, x1, y1, dx, dy, de_pe, tipo in ((462, 214, 486, 250, 8.4, 7.2, False, 1), (449, 226, 456, 250, 7, 7.2, False, 0), (344, 424, 398, 470, 9, 6.6, False, 0), (445, 444, 460, 466, 7.4, 7.2, True, 1), (474, 444, 488, 466, 7, 7.2, True, 1),
                                               (439, 446, 439, 466, 9, 4.6, False, 0), (510, 442, 522, 466, 10, 7.6, False, 1), (433, 530, 458, 540, 8, 8, True, 1)):
        y = y0
        while y <= y1:
            x = x0
            while x <= x1:
                if r.random() < 0.93:
                    k.smd(x, y, de_pe, tipo, 0.92 if tipo else 0.8)
                x += dx
            y += dy
    for x, y, t in ((412, 269, 1), (412, 284.6, 1), (412, 304.7, 1), (391, 369.5, 0), (357, 399, 0), (420, 450, 0), (420, 458, 0), (619, 387, 1), (627, 387, 1)):
        k.smd(x, y, False, t, 0.9)
    for x, y in ((362, 480), (360, 510)):
        k.smd(x, y, False, 1, 1.9)
    # O cristal do relógio: base de cerâmica e tampa de metal.
    p.caixa((0, 0, 0), (3.4, 3.6, 0.7), CERAMICA, 0.1, giro=no(391, 411.7, 0.35))
    p.caixa((0, 0, 0), (2.8, 3.0, 0.3), PRATA, 0.1, giro=no(391, 411.7, 0.8))
    k.ocupado += [(338, 418, 402, 474), (382, 402, 400, 422), (428, 438, 528, 472), (442, 208, 492, 256), (404, 262, 420, 312), (350, 470, 374, 520)]
    for _ in range(620):
        x, y = r.uniform(74, 934), r.uniform(56, 922)
        if k.livre(x, y, 2):
            k.via(x, y)

    # O que está escrito nela.
    k.escrito("Designed In Taipei", 470, 59, 2.7, fonte="segoeui.ttf", esticado=1.05)
    k.escrito("GIGABYTE", 256, 613, 3.5, esticado=1.04)
    k.escrito("B550M AORUS ELITE", 503, 744, 3.0, fonte="segoeui.ttf")
    k.escrito("DDR4", 664, 132, 2.6, giro=90)
    k.escrito("Socket AM4", 678, 148, 2.4, giro=90, fonte="segoeui.ttf")
    k.escrito("ErP Ready", 936, 556, 2.1, giro=90, fonte="segoeui.ttf")
    k.escrito("REV:1.0", 70, 884, 1.5, giro=90)
    for s, x, y in (("ATX_12V", 235, 54), ("CPU_FAN", 604, 110), ("LED_CPU", 242, 598), ("M_BIOS", 384, 542), ("PCIEX16", 199, 690), ("PCIEX1", 196, 802), ("PCIEX4", 195, 872), ("F_AUDIO", 148, 926), ("LED_C1", 254, 926), ("D_LED1", 302, 926), ("TPM", 352, 926), ("COM", 411, 926), ("F_USB1", 500, 926), ("F_U32", 580, 926), ("F_PANEL", 660, 926), ("SYS_FAN2", 795, 926), ("QFLASH_PLUS", 864, 926), ("CLR_CMOS", 716, 856), ("SYS_FAN1", 252, 545), ("CE", 194, 846), ("FC", 194, 822)):
        k.escrito(s, x, y, 2.6 if s in ("CE", "FC") else 1.5)
    for s, x, y in (("D_LED2", 938, 208), ("LED_C2", 938, 172), ("M2A_CPU", 616, 640), ("M2B_SB", 642, 786), ("DDR4_A1", 700, 640), ("SATA3 0", 940, 742), ("SATA3 1 2 3", 940, 872)):
        k.escrito(s, x, y, 1.4, giro=90)
    k.escrito("USB3.2", 608, 926, 1.6)


def costas_da_placa(p):
    """O lado de trás, que encosta na bandeja: soldas, trilhas e a chapa que segura o watercooler."""
    T = na_tampa(0, MY + 1.6, 0)
    def onde(x, y, h=0.0):
        u, v = P(x, y)
        return T @ mover(-(MX + u), MZ - v, h)
    k = Placa(p, onde)
    r = random.Random(12)
    # No espelho a trilha corre para o outro lado; a malha é aberta, então a ordem dos pontos vai trocada.
    def fio(pts, w, m=TRILHA, h=0.03, lado=0.0):
        o = P(0, 0)
        q = [Vector((-(P(x, y)[0] - o[0]), o[1] - P(x, y)[1])) for x, y in pts]
        vs = []
        for i, a in enumerate(q):
            u = (a - q[i - 1]).normalized() if i else None
            v = (q[i + 1] - a).normalized() if i + 1 < len(q) else None
            nu, nv = (Vector((-t.y, t.x)) if t else None for t in (u, v))
            m_ = (nu + nv) if nu and nv else (nu or nv)
            m_ = m_ / m_.dot(nu or nv)
            vs += [(*(a + m_ * (lado - w / 2)), 0), (*(a + m_ * (lado + w / 2)), 0)]
        p.malha(vs, [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(len(q) - 1)], m, mx=onde(0, 0, h))
    k.fio = fio
    for pts, n in (([(600, 300), (650, 300), (700, 250)], 22), ([(600, 350), (700, 350)], 24), ([(600, 400), (650, 400), (700, 450)], 20), ([(460, 470), (460, 540), (400, 600), (400, 706)], 20), ([(560, 470), (560, 640), (640, 720), (640, 800)], 14),
                   ([(500, 220), (500, 160), (440, 100), (300, 100)], 14), ([(740, 620), (740, 760), (680, 820), (560, 820)], 14), ([(330, 200), (330, 460), (250, 540), (250, 700)], 12), ([(860, 120), (860, 700)], 10), ([(150, 660), (150, 860)], 8), ([(820, 640), (900, 720), (900, 860)], 8)):
        k.feixe(pts, n)
    def solda(x, y, l=0.95):
        p.caixa((0, 0, 0), (l, l, 0.7), ESTANHO, 0, giro=onde(x, y, 0.2))
    def fileira(x0, y0, x1, y1, n):
        for i in range(n):
            solda(x0 + (x1 - x0) * i / (n - 1), y0 + (y1 - y0) * i / (n - 1))
    for x in (712, 738, 765, 791):
        for dx in (-7, 0, 7):
            fileira(x + dx, 96, x + dx, 590, 58)
        k.ocupado.append((x - 14, 80, x + 14, 606))
    for y, x1, n in ((714, 530, 46), (860, 530, 46), (785, 300, 12)):
        for dy in (-8, 0, 8):
            fileira(220, y + dy, x1, y + dy, n)
        k.ocupado.append((206, y - 16, x1 + 10, y + 16))
    for dx in (-8, 8):
        fileira(915 + dx, 245, 915 + dx, 408, 12)
        fileira(210, 81 + dx, 260, 81 + dx, 4)
    for x0, x1, y, n in ((125, 170, 906, 5), (232, 272, 910, 4), (282, 322, 910, 4), (330, 376, 907, 6), (480, 525, 906, 5), (575, 640, 902, 10), (670, 764, 910, 10)):
        fileira(x0, y, x1, y, n)
    C = na_tampa(SOQUETE[0], MY + 1.6, SOQUETE[1])
    chapa = mat("chapa de tras", 0.050, 0.42, 0.6)
    p.chapa(arredonda([(-34, -53), (34, -53), (34, 53), (-34, 53)], 7, 4), [arredonda([(-15, -15), (15, -15), (15, 15), (-15, 15)], 2, 3)], 1.6, chapa, mx=C)
    for s in (-1, 1):
        p.chapa(arredonda([(s * 21 - 3.4, -44), (s * 21 + 3.4, -44), (s * 21 + 3.4, 44), (s * 21 - 3.4, 44)], 3.2, 4), [], 1.4, chapa, mx=C @ mover(z=1.6))
        for t in (-1, 1):
            p.cil(tuple((C @ mover(s * 27, t * 45, 1.6)).translation), 4.0, 2.2, ACO_CLARO, eixo="y", lados=22)
    for i in range(9):
        for j in range(9):
            if (i + j) % 2 == 0:
                p.caixa((0, 0, 0), (1.4, 1.0, 0.6), CERAMICA if j % 3 else ESTANHO, 0, giro=C @ mover(-11 + i * 2.75, -11 + j * 2.75, 0.3))
    k.ocupado.append((370, 145, 624, 541))
    for x, y in FUROS:
        k.fixacao(x, y, False)
    for c in ((280, 130, 360, 420, 11, 9), (120, 640, 200, 700, 10, 8), (420, 740, 620, 840, 11, 9), (640, 640, 700, 700, 9, 8), (820, 140, 890, 420, 11, 9), (830, 520, 930, 690, 10, 9), (100, 120, 260, 240, 12, 10)):
        k.campo(*c, cheio=0.45, r=r)
    for _ in range(760):
        x, y = r.uniform(74, 934), r.uniform(56, 922)
        if k.livre(x, y, 2):
            k.via(x, y, 0.36)
    k.escrito("B550M AORUS ELITE", 330, 330, 2.6, giro=90)
    k.escrito("Designed In Taipei", 480, 928, 2.4, fonte="segoeui.ttf")
    k.escrito("GIGABYTE", 200, 330, 3.4, giro=90)


def entradas(p):
    """A chapa impressa da traseira e os conectores dela."""
    E = quadro((-229.4, 51.5, 337.0), (0, 0, -1), (-1, 0, 0))  # x local desce, y local vai para a porta
    p.chapa(ret(-79, -22, 79, 22, 1), [], 0.6, mat("chapa da entrada", 0.012, 0.4), mx=E @ mover(z=-0.4))
    p.chapa(ret(-79.4, -22.4, 79.4, 22.4, 1), [ret(-77.6, -20.6, 77.6, 20.6, 0.5)], 0.5, ACO_CLARO, mx=E @ mover(z=-0.4))
    ex, ey = lambda x: (x - 250) / 480 * 158.75, lambda y: (82 - y) / 155 * 44.5
    p.marca("aguia", 13, BRANCO, E @ mover(ex(125), ey(57), 0.3))
    for x0, y0, x1, y1 in ((168, 72, 215, 22), (180, 72, 222, 28), (196, 96, 222, 68), (290, 60, 318, 30)):
        d = Vector((x1 - x0, y1 - y0)).normalized() * 2.2
        p.chapa([(ex(x), ey(y)) for x, y in ((x0 - d.y, y0 + d.x), (x1 - d.y, y1 + d.x), (x1 + d.y, y1 - d.x), (x0 + d.y, y0 - d.x))], [], 0.05, CINZA, mx=E @ mover(z=0.22), so_topo=True)
    azul = mat("usb azul", (0.02, 0.12, 0.55), 0.4)
    def usb(x, y, m):
        p.caixa((0, 0, 0), (13.4, 6.4, 1.6), ACO_CLARO, 0.3, giro=E @ mover(ex(x), ey(y), 0.7))
        p.caixa((0, 0, 0), (12.2, 5.2, 0.2), PLAST2, 0, giro=E @ mover(ex(x), ey(y), 1.5))
        p.caixa((0, 0, 0), (10.4, 2.0, 0.4), m, 0, giro=E @ mover(ex(x), ey(y) + 0.9, 1.6))
    for x, y, m in ((62, 60, PLAST), (62, 85, PLAST), (240, 66, azul), (240, 90, azul), (340, 104, PLAST), (340, 130, PLAST), (404, 104, azul), (404, 130, azul)):
        usb(x, y, m)
    p.cil(tuple((E @ mover(ex(62), ey(121), -0.2)).translation), 6.2, 1.6, ACO_CLARO, eixo="-x", lados=28)
    for dy, m in ((2.6, mat("ps2 verde", (0.05, 0.35, 0.16), 0.5)), (-2.6, mat("ps2 roxo", (0.18, 0.08, 0.40), 0.5))):
        p.caixa((0, 0, 0), (9.6 if dy > 0 else 9.6, 5, 0.5), m, 0.2, giro=E @ mover(ex(62), ey(121) + dy, 1.5))
    p.chapa(ret(-19, -4.6, 19, 4.6, 1.5), [], 2.6, mat("dvi", 0.62, 0.5), mx=E @ mover(ex(147), ey(124), 0.2))
    for s in (-1, 1):
        p.cil(tuple((E @ mover(ex(147) + s * 16.6, ey(124), 0.2)).translation), 2.2, 4.4, ACO_CLARO, eixo="-x", lados=6, chanfro=0)
    for i in range(8):
        for j in range(3):
            p.caixa((0, 0, 0), (0.9, 0.9, 0.2), PLAST2, 0, giro=E @ mover(ex(147) - 8.6 + i * 2.1, ey(124) - 2 + j * 2, 2.9))
    p.chapa([(-7.6, 2.6), (7.6, 2.6), (7.6, -0.6), (5.6, -2.8), (-5.6, -2.8), (-7.6, -0.6)], [], 1.6, ACO_CLARO, mx=E @ mover(ex(240), ey(125), 0.1))
    p.chapa([(-6.6, 1.7), (6.6, 1.7), (6.6, -0.4), (5, -1.9), (-5, -1.9), (-6.6, -0.4)], [], 0.1, PLAST2, mx=E @ mover(ex(240), ey(125), 1.7), so_topo=True)
    p.caixa((0, 0, 0), (16.4, 13.6, 2), ACO_CLARO, 0.3, giro=E @ mover(ex(340), ey(68), 0.8))
    p.chapa([(-6, 4.6), (6, 4.6), (6, -3), (3.4, -3), (3.4, -5), (-3.4, -5), (-3.4, -3), (-6, -3)], [], 0.1, PLAST2, mx=E @ mover(ex(340), ey(68), 1.85), so_topo=True)
    for y, c in ((52, (0.10, 0.30, 0.62)), (86, (0.16, 0.50, 0.14)), (120, (0.70, 0.22, 0.22))):
        p.torno([(1.9, 0.2), (1.9, 1.7), (2.4, 2.2), (4.2, 2.2), (4.6, 1.6), (4.6, 0)][::-1], mat(f"som {y}", c, 0.45), mx=E @ mover(ex(453), ey(y), 0), lados=24)
        p.torno([(1.9, 0.4), (0, 0.4)], PLAST2, mx=E @ mover(ex(453), ey(y), 0), lados=16)


def placa_mae():
    p = Peca("placa-mae", grade=11)
    canto = arredonda(ret(MX, MZ - 244, MX + 244, MZ), 2.2, 4)
    p.chapa(canto, [], 1.6, PCB, mx=na_porta(0, MY + 1.6, 0))
    frente_da_placa(p)
    costas_da_placa(p)
    entradas(p)
    return p


def ssd_kingston():
    """Kingston FURY Renegade com dissipador: 80 x 23,7 x 10,5 mm, com o painel do meio cortado na diagonal."""
    p = Peca("ssd kingston")
    N = no(290, 640, 2.2) @ mover(39.5)  # do parafuso, na esquerda, ao conector
    casca = mat("dissipador do kingston", 0.014, 0.45, 0.25)
    p.caixa((0, 0, 0), (80, 22, 0.9), PCB, 0.05, giro=N @ mover(z=0.4))
    p.caixa((0, 0, 0), (3.6, 19, 0.95), OURO, 0, giro=N @ mover(38.4, 0, 0.42))
    p.chapa([(35.5, 11.8), (-39.6, 11.8), (-39.6, 3.2), (-36.6, 3.2), (-36.6, -3.2), (-39.6, -3.2), (-39.6, -11.8), (35.5, -11.8)], [], 5.6, casca, mx=N @ mover(z=1.0))
    # Três painéis por cima, separados por dois cortes inclinados, e um sulco comprido de cada lado.
    d = 4.0
    for x0, x1, z, m in ((-35.4, -15.4, 1.5, casca), (-13.8, 14.8, 2.1, casca), (16.4, 35.0, 1.5, casca)):
        ini, fim = x0 > -30, x1 < 30
        q = [(x0 - (d if ini else 0), -9.0), (x1 - (d if fim else 0), -9.0), (x1 + (d if fim else 0), 9.0), (x0 + (d if ini else 0), 9.0)]
        p.chapa(q, [], z, m, mx=N @ mover(z=6.6))
    for s in (-1, 1):
        p.caixa((0, 0, 0), (73, 1.2, 2.6), casca, 0.4, giro=N @ mover(-2, s * 10.9, 7.4))
    p.texto("KINGSTON", 1.5, BRANCO, N @ mover(-3.6, 5.0, 8.72), esticado=1.25)
    p.texto("FURY", 6.6, BRANCO, N @ mover(0, -1.0, 8.72), fonte="ariblk.ttf", inclina=0.22)
    p.texto("RENEGADE", 1.7, BRANCO, N @ mover(25.6, -4.6, 8.12), esticado=1.05)
    p.texto("PCIe 4.0 NVMe M.2", 1.1, CINZA, N @ mover(-26, 4.8, 8.12))
    return p


def ssd_xpg():
    """XPG GAMMIX S11 Pro: dissipador preto com duas ondas vermelhas que se fecham no meio."""
    p = Peca("ssd xpg")
    N = no(325, 785, 2.2) @ mover(39.5)
    vermelho, preto = mat("vermelho xpg", (0.42, 0.008, 0.014), 0.30, 0.75), mat("preto xpg", 0.008, 0.35, 0.4)
    p.caixa((0, 0, 0), (80, 22, 0.9), PCB, 0.05, giro=N @ mover(z=0.4))
    p.caixa((0, 0, 0), (3.6, 19, 0.95), OURO, 0, giro=N @ mover(38.4, 0, 0.42))
    p.chapa([(35.4, 10.9), (-39.4, 10.9), (-39.4, 3), (-36.4, 3), (-36.4, -3), (-39.4, -3), (-39.4, -10.9), (35.4, -10.9)], [], 2.6, preto, mx=N @ mover(z=1.0))
    # Cada onda é uma casca que nasce fina, engorda até quase tocar a outra e abre de novo.
    borda = [(-35.0, 9.6), (-28, 8.2), (-18, 5.6), (-8, 3.0), (2, 1.5), (12, 1.3), (22, 2.0), (31, 3.2), (39.2, 4.6)]
    for s in (-1, 1):
        vs, n = [], 9
        for x, y0 in borda:
            for j in range(n):
                k = j / (n - 1)
                y = y0 + (10.9 - y0) * k
                alto = 3.7 + (1.1 + 0.30 * (10.9 - y0)) * sin(PI * min(k * 1.25 + 0.06, 1)) ** 0.8
                vs.append((x, s * y, alto if 0 < j < n - 1 else 3.5))
        fs = [(i * n + j, (i + 1) * n + j, (i + 1) * n + j + 1, i * n + j + 1) for i in range(len(borda) - 1) for j in range(n - 1)]
        p.malha(vs, fs if s > 0 else [f[::-1] for f in fs], vermelho, mx=N, liso=True)
        p.malha([(borda[-1][0], s * borda[-1][1], 3.5)] + [(39.2, vs[(len(borda) - 1) * n + j][1], vs[(len(borda) - 1) * n + j][2]) for j in range(n)], [tuple(range(n + 1))[:: s]], vermelho, mx=N)
    p.texto("XPG", 5.2, BRANCO, N @ mover(-26, 0, 3.62), fonte="ariblk.ttf", inclina=0.25, esticado=1.05)
    return p


def pinos_am4():
    """Os 1.331 pinos vistos de frente (x, y em mm, com a gravação em pé): 39 por 39, menos o vão do meio, os cantos e as quatro marcas."""
    fora = {(9, 15), (9, 16), (29, 14), (29, 15), (9, 22), (9, 23), (29, 22), (29, 23), (37, 37), (38, 37), (37, 38), (38, 38)}
    fora |= {(a, b) for x, y in ((0, 0), (38, 0), (0, 38)) for a, b in ((x, y), (abs(x - 1), y), (x, abs(y - 1)))}
    todos = [(19 - c, 19 - l) for l in range(39) for c in range(39) if (c, l) not in fora and not (13 <= c <= 25 and 13 <= l <= 25)]
    assert len(todos) == 1331, len(todos)
    return todos


def processador():
    """Ryzen 7 5800XT, medido nas fotos de frente e de trás: 40 x 40 mm, com a tampa de 38 mm de cantos redondos e os pinos embaixo.

    No soquete AM4 em pé ele fica com a gravação lida para baixo. Sozinho na tela, o programa o endireita.
    """
    p = Peca("processador")
    U = na_porta(SOQUETE[0], MY, SOQUETE[1]) @ mover(z=ALTO_SOQUETE + 0.04) @ rot(-90, "Z")
    verde = mat("substrato", (0.007, 0.056, 0.030), 0.42)
    p.caixa((0, 0, 0), (40, 40, 1.1), verde, 0.08, giro=U @ mover(z=0.55))
    p.chapa([(-19.6, -19.6), (-18.9, -19.6), (-19.6, -18.9)], [], 0.02, OURO, mx=U @ mover(z=1.1), so_topo=True)
    p.chapa(ret(-18.75, -18.75, 18.75, 18.75, 3.9, 8), [], 0.4, mat("cola da tampa", 0.006, 0.5), mx=U @ mover(z=1.05))
    # A tampa de cobre niquelado: a parede reta e a quina de cima arredondada.
    metal = mat("tampa do processador", (0.56, 0.545, 0.52), 0.36, 0.62)
    voltas = [ret(-19.03 + e, -18.95 + e, 19.03 - e, 18.95 - e, 3.9 - e, 9) for e in (0.12, 0, 0, 0.06, 0.20, 0.42)]
    n, zs = len(voltas[0]), (1.30, 1.42, 3.25, 3.48, 3.63, 3.70)
    p.malha([(x, y, z) for v, z in zip(voltas, zs) for x, y in v], [(q * n + i, q * n + (i + 1) % n, (q + 1) * n + (i + 1) % n, (q + 1) * n + i) for q in range(5) for i in range(n)], metal, liso=True, mx=U)
    p.chapa(voltas[-1], [], 0, metal, mx=U @ mover(z=3.70), so_topo=True)
    # A gravação a laser. O lote e o número de série são de cada peça, então ficam de fora.
    risco = mat("gravado no metal", (0.050, 0.047, 0.044), 0.62)
    G = U @ mover(z=3.71)
    for nome, larg, x, y in (("ryzen linha", 22.52, -3.6, 14.79), ("ryzen amd", 6.918, -9.138, 7.119), ("ryzen", 24.97, -0.127, 2.31), ("ryzen selo", 2.784, -13.85, -14.68)):
        p.marca(nome, larg, risco, G @ mover(x, y), esp=0.01)
    for i, linha in enumerate(("100-000001582", "DIFFUSED IN USA", "DIFFUSED IN TAIWAN", "MADE IN CHINA", "© 2020 AMD")):
        p.texto(linha, 1.045, risco, G @ mover(-3.5, -8.6 - i * 1.403), fonte="lucon.ttf", esp=0.01, centro=False)
    p.texto("D", 1.045, risco, G @ mover(-9.2, -15.0), fonte="lucon.ttf", esp=0.01)
    # O código quadrado, com a borda em L e a borda alternada. O miolo é só desenho.
    dado, q, lado = random.Random(5800), 22, 6.1 / 22
    M = G @ mover(-9.7 - 3.05, -9.46 - 3.05)
    for j in range(q):
        cheias = [i == 0 or j == 0 or (j == q - 1 and i % 2 == 0) or (i == q - 1 and j % 2 == 1) or (0 < i < q - 1 and 0 < j < q - 1 and dado.random() < 0.5) for i in range(q)]
        i = 0
        while i < q:
            f = i
            while f < q and cheias[f]:
                f += 1
            if f > i:
                p.chapa(ret(i * lado, j * lado, f * lado, (j + 1) * lado), [], 0.01, risco, mx=M, so_topo=True)
            i = f + 1
    # Embaixo: o anel de solda e o pino dourado de cada furo, e o canto do pino A1.
    anel, pino = mat("solda do pino", (0.50, 0.47, 0.38), 0.34, 0.9), mat("pino dourado", (0.72, 0.50, 0.19), 0.26, 1.0)
    vs, fs, va, fa = [], [], [], []
    for x, y in pinos_am4():
        o = len(vs)
        vs += [(x + 0.16 * cos(TAU * i / 6), y + 0.16 * sin(TAU * i / 6), z) for z in (0, -1.92, -2.05) for i in range(6)][:12] + [(x + 0.09 * cos(TAU * i / 6), y + 0.09 * sin(TAU * i / 6), -2.05) for i in range(6)]
        fs += [(o + g + i, o + g + 6 + i, o + g + 6 + (i + 1) % 6, o + g + (i + 1) % 6) for g in (0, 6) for i in range(6)] + [tuple(o + 12 + i for i in range(6))[::-1]]
        a = len(va)
        va += [(x + 0.42 * cos(TAU * i / 8), y + 0.42 * sin(TAU * i / 8), -0.03) for i in range(8)]
        fa.append(tuple(a + i for i in range(8))[::-1])
    p.malha(vs, fs, pino, liso=True, mx=U)
    p.malha(va, fa, anel, mx=U)
    p.malha([(-19.7, -19.7, -0.03), (-17.6, -19.7, -0.03), (-19.7, -17.6, -0.03)], [(0, 2, 1)], OURO, mx=U)
    return p
