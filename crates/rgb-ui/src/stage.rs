//! O computador em 3D na janela: de onde se olha, a peça em foco e a cor que cada uma tem agora.

use std::thread::JoinHandle;
use std::time::Instant;

use rgb_core::color::{BLACK, mix};
use rgb_core::{Color, Config, Kind, Part, Spot};
use rgb_model::{Camera, LAMP_NAMES, LAMPS, LEDS, Mood, PIECES, Piece, Scene, Seat, V3, Viewer, door_blocks};
use slint::{Image, Rgb8Pixel, SharedPixelBuffer};

use crate::catalog::{Focus, ITEMS, item_of};

/// O gabinete inteiro, visto da porta e um pouco da frente.
const WHOLE: Camera = Camera { target: [0.0, 0.0, 207.0], around: 32.0, above: 11.0, distance: 1360.0 };
const INSIDE: Camera = Camera { target: [-30.0, 0.0, 205.0], around: 24.0, above: 9.0, distance: 1330.0 };
/// O fundo da tela atrás dele, o mesmo do quadro na janela (#1a1a1b).
const BACK: [f32; 3] = [0.102, 0.102, 0.106];
/// O fundo da faixa da atualização (#131314).
const HERO_BACK: [f32; 3] = [0.0745, 0.0745, 0.0784];
/// Voltas por segundo das ventoinhas. As de verdade giram tanto que as pás somem.
const SPIN: f32 = 0.4;
/// Quão firme a câmera segue: voando até uma peça e sendo levada pelo mouse.
const FLIGHT: f32 = 5.2;
const HAND: f32 = 20.0;

/// Quanto a imagem vai para a direita com a ficha à mostra.
const ASIDE: f32 = 0.27;
/// Onde estão as ventoinhas do radiador.
const COOLER: [(&str, V3); 3] = [("radiador-1", [-134.0, -28.0, 409.0]), ("radiador-2", [-13.0, -28.0, 409.0]), ("radiador-3", [108.0, -28.0, 409.0])];

/// O nome da peça no modelo. A quarta ventoinha da frente não teria onde ficar.
pub fn piece_of(config: &Config, part: &Part) -> Option<&'static str> {
    let at = config.parts.iter().filter(|p| p.kind == part.kind && (p.kind != Kind::Fan || p.spot == part.spot)).position(|p| p.id == part.id)?;
    let from = |first: usize, room: usize| (at < room).then(|| LAMP_NAMES[first + at]);
    match part.kind {
        Kind::Fan => match part.spot {
            Spot::Front => from(0, 3),
            Spot::Side => from(3, 2),
            Spot::Bottom => from(5, 2),
            Spot::Rear => from(7, 1),
            Spot::Top => from(8, 3),
        },
        Kind::Pump => from(11, 1),
        Kind::Memory => from(12, 4),
        Kind::Strip => from(16, 1),
        Kind::Graphics => from(17, 1),
        Kind::Board | Kind::Plain => None,
    }
}

/// De que componente é uma peça do modelo: as pás são da ventoinha, e os tubos, do watercooler.
fn whole(piece: &str) -> &str {
    match piece.trim_start_matches("pas ") {
        "tubos" => "bomba",
        "placa-1" | "placa-2" | "placa-3" => "placa de video",
        "alavanca" => BOARD,
        name => name,
    }
}

/// Os cantos do soquete, na placa-mãe. No computador montado, a bomba cobre o processador: é por aqui que se chega nele.
const SOCKET: [V3; 4] = [[-130.0, 64.0, 354.0], [-83.0, 64.0, 354.0], [-83.0, 64.0, 308.0], [-130.0, 64.0, 308.0]];
const CHIP: &str = "processador";
const BOARD: &str = "placa-mae";
/// Quanto se vê dos pentes de memória quando se olha a placa-mãe: meio transparentes, até o mouse passar neles. A metade certa das
/// amostras de cada ponto sai lisa, sem chuvisco.
const GHOST: f32 = 0.5;

fn is_stick(piece: &str) -> bool {
    piece.starts_with("memoria-")
}

/// Quantos milímetros o processador sai do soquete.
const OUT: f32 = 36.0;
/// Quantos milímetros cada beirada dele sobe para desencaixar.
const LOOSE: f32 = 12.0;
/// O processador saindo do soquete, em segundos: a câmera chega perto, a alavanca levanta, solta-se a beirada da frente, depois a de
/// trás, ele vem inteiro para a frente, a placa-mãe some e, já fora, ele gira até a gravação ficar em pé.
const LEVER_AT: (f32, f32) = (0.40, 1.15);
const FRONT_AT: (f32, f32) = (1.05, 1.60);
const BACK_AT: (f32, f32) = (1.50, 2.05);
const LIFT_AT: (f32, f32) = (1.95, 2.65);
const TURN_AT: (f32, f32) = (2.50, 3.20);
const CLOSER_AT: f32 = 1.90;
const BOARD_GONE_AT: f32 = 2.55;
const PULLED: f32 = 3.25;
/// De onde se vê a alavanca levantar e ele desencaixar: mais de lado, para aparecerem o vão e os pinos.
const SOCKET_VIEW: Camera = Camera { target: [-102.0, 56.0, 329.0], around: 42.0, above: 15.0, distance: 185.0 };

/// Quanto de um trecho já passou, saindo e chegando devagar.
fn ease(at: f32, (from, to): (f32, f32)) -> f32 {
    let k = ((at - from) / (to - from)).clamp(0.0, 1.0);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}

/// O soquete neste instante da animação.
fn seat(pull: f32) -> Seat {
    let whole = (OUT - LOOSE) * ease(pull, LIFT_AT);
    Seat { lever: ease(pull, LEVER_AT), front: LOOSE * ease(pull, FRONT_AT) + whole, back: LOOSE * ease(pull, BACK_AT) + whole, turn: ease(pull, TURN_AT) }
}

/// O que há sob o mouse.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Under {
    Part(u32),
    /// Dá para olhar de perto, mas não tem luz: o lugar dele em `ITEMS`.
    Item(usize),
}

/// Os lugares da tela em que há um computador desenhado: o grande, o da atualização e, daí em diante, os pequenos.
const MAIN: usize = 0;
const HERO: usize = 1;
const PORTRAITS: usize = 2;

/// Um número que vai até onde se quer sem tranco nem balanço.
#[derive(Clone, Copy, Default)]
struct Glide {
    at: f32,
    to: f32,
    speed: f32,
}

impl Glide {
    fn new(at: f32) -> Glide {
        Glide { at, to: at, speed: 0.0 }
    }

    fn step(&mut self, firm: f32, time: f32) {
        let gap = self.at - self.to;
        let push = (self.speed + firm * gap) * time;
        let left = (-firm * time).exp();
        self.speed = (self.speed - firm * push) * left;
        self.at = self.to + (gap + push) * left;
    }

    fn moving(&self, small: f32) -> bool {
        (self.at - self.to).abs() > small || self.speed.abs() > small * 4.0
    }
}

pub struct Stage {
    viewer: Option<Viewer>,
    /// O modelo abrindo, noutro fio de execução.
    opening: Option<JoinHandle<Option<Viewer>>>,
    /// O modelo não abriu: nem a placa de vídeo nem o Windows desenham 3D.
    pub broken: bool,
    size: (u32, u32),
    target: [Glide; 3],
    around: Glide,
    above: Glide,
    /// Em escala: ir de 400 a 800 é o mesmo passo que de 800 a 1600.
    distance: Glide,
    held: bool,
    focus: Option<Focus>,
    /// Chegou-se à memória pela placa-mãe: é para lá que se volta.
    from_board: bool,
    /// 0 fechada, 1 aberta.
    door: Glide,
    /// O resto do computador saindo de cena: 1 é o componente sozinho, na luz de estúdio.
    alone: Glide,
    aside: Glide,
    /// Em que segundo está a saída do processador: 0 no soquete, `PULLED` fora dele. Na volta, corre para trás.
    pull: f32,
    /// A pessoa abriu a porta, sem peça em foco.
    pub open: bool,
    /// A ficha está recolhida: o componente fica no meio.
    pub folded: bool,
    /// Quanto de cada peça se vê, e o quanto ela está clara.
    seen: [(Glide, Glide); PIECES],
    moods: [Mood; PIECES],
    mouse: Option<(f32, f32)>,
    asked: bool,
    /// O último ponto procurado e a peça que estava nele.
    found: (f32, f32),
    over: Option<usize>,
    spin: f32,
    last: Option<Instant>,
    leds: Box<[[[f32; 3]; LEDS]; LAMPS]>,
    /// As duas últimas imagens entregues: a que a tela mostra e a anterior, que volta a servir de papel.
    sheets: Vec<SharedPixelBuffer<Rgb8Pixel>>,
    frames: u32,
    flying: bool,
}

impl Default for Stage {
    fn default() -> Stage {
        Stage {
            viewer: None,
            opening: None,
            broken: false,
            size: (0, 0),
            target: WHOLE.target.map(Glide::new),
            around: Glide::new(WHOLE.around),
            above: Glide::new(WHOLE.above),
            distance: Glide::new(WHOLE.distance.ln()),
            held: false,
            focus: None,
            from_board: false,
            door: Glide::default(),
            alone: Glide::default(),
            aside: Glide::default(),
            pull: 0.0,
            open: false,
            folded: false,
            seen: [(Glide::new(1.0), Glide::new(1.0)); PIECES],
            moods: [Mood::default(); PIECES],
            mouse: None,
            asked: false,
            found: (0.0, 0.0),
            over: None,
            spin: 0.0,
            last: None,
            leds: Box::new([[[0.0; 3]; LEDS]; LAMPS]),
            sheets: Vec::new(),
            frames: 0,
            flying: false,
        }
    }
}

impl Stage {
    /// Começa a abrir o modelo. Leva um terço de segundo, e a janela não fica presa esperando.
    pub fn prepare(&mut self) {
        if self.viewer.is_none() && self.opening.is_none() && !self.broken {
            self.opening = Some(std::thread::spawn(|| Viewer::new(include_bytes!("../../../assets/computador/modelo.bin")).ok()));
        }
    }

    /// O modelo, se já abriu.
    fn viewer(&mut self) -> Option<&mut Viewer> {
        self.prepare();
        if let Some(opening) = self.opening.take_if(|o| cfg!(test) || o.is_finished()) {
            self.viewer = opening.join().ok().flatten();
            self.broken = self.viewer.is_none();
        }
        self.viewer.as_mut()
    }

    /// Devolve a memória do modelo, uns 100 MB. A última imagem continua na tela, e ele volta a abrir no próximo desenho.
    pub fn sleep(&mut self) {
        self.rest();
        self.viewer = None;
    }

    fn camera(&self) -> Camera {
        Camera { target: self.target.map(|g| g.at), around: self.around.at, above: self.above.at, distance: self.distance.at.exp() }
    }

    /// Voa até `camera` pelo lado mais curto.
    fn fly(&mut self, camera: Camera) {
        for (g, to) in self.target.iter_mut().zip(camera.target) {
            g.to = to;
        }
        self.around.to = self.around.at + (camera.around - self.around.at + 180.0).rem_euclid(360.0) - 180.0;
        self.above.to = camera.above;
        self.distance.to = camera.distance.ln();
        self.held = false;
    }

    /// Chega perto de uma peça do modelo: a porta abre, o resto sai de cena e fica só o componente.
    pub fn enter(&mut self, piece: &str) {
        if let Some(focus) = Focus::on(piece) {
            self.go(focus);
        }
    }

    pub fn go(&mut self, focus: Focus) {
        let from_board = self.focus.is_some_and(|f| f.shows(BOARD));
        let stick = |f: Focus| f.shows("memoria-1");
        self.from_board = stick(focus) && (from_board || self.from_board && self.focus.is_some_and(stick));
        self.focus = Some(focus);
        if focus.shows(CHIP) {
            if from_board && self.pull < CLOSER_AT {
                // Da placa-mãe para ele, vê-se o soquete abrir.
                return self.fly(SOCKET_VIEW);
            }
            if self.pull == 0.0 {
                self.pull = PULLED;
            }
        }
        self.fly(focus.camera());
    }

    pub fn focus(&self) -> Option<Focus> {
        self.focus
    }

    /// Para onde se volta daqui, se não for para o gabinete.
    pub fn home(&self) -> Option<Focus> {
        self.focus?.home().or_else(|| self.from_board.then(|| Focus::on(BOARD)).flatten())
    }

    /// O componente seguinte da lista, ou o anterior.
    pub fn turn(&mut self, by: i32) {
        let at = self.focus.map_or(0, |f| f.item as i32 + by);
        self.go(Focus::item(at.rem_euclid(ITEMS.len() as i32) as usize));
    }

    /// Sem componente nenhum em foco, mas de porta aberta e mais de perto: é onde estão as luzes do gabinete.
    pub fn open_up(&mut self) {
        (self.focus, self.open) = (None, true);
        self.fly(INSIDE);
    }

    pub fn leave(&mut self) {
        self.focus = None;
        self.open = false;
        self.fly(WHOLE);
    }

    pub fn focused(&self) -> bool {
        self.focus.is_some()
    }

    /// Saiu do lugar de sempre: dá para voltar.
    pub fn away(&self) -> bool {
        let home = (self.around.to - WHOLE.around + 180.0).rem_euclid(360.0) - 180.0;
        self.focused() || self.open || home.abs() > 1.0 || (self.above.to - WHOLE.above).abs() > 1.0 || (self.distance.to - WHOLE.distance.ln()).abs() > 0.02
    }

    /// Arrastar gira. `x` e `y` em pontos da tela.
    pub fn drag(&mut self, x: f32, y: f32) {
        self.around.to -= x * 0.32;
        // Sozinho, o componente se vê por todos os lados.
        let low = if self.focused() { -84.0 } else { -60.0 };
        self.above.to = (self.above.to + y * 0.26).clamp(low, 84.0);
        self.held = true;
    }

    pub fn zoom(&mut self, by: f32) {
        let usual = self.focus.map_or(WHOLE.distance, |f| f.camera().distance);
        self.distance.to = (self.distance.to - by * 0.0016).clamp((usual * 0.42).ln(), (usual * 1.7).ln());
        self.held = true;
    }

    /// O mouse mudou de lugar, em pixels da imagem; `None`, saiu dela.
    pub fn point(&mut self, at: Option<(f32, f32)>) {
        self.mouse = at;
        self.asked = true;
    }

    /// Descobre já que peça está neste ponto, pelo último quadro.
    pub fn find(&mut self, at: (f32, f32)) {
        self.found = at;
        let scene = Scene { camera: self.camera(), back: BACK, leds: &self.leds, pieces: &self.moods, spin: self.spin, door: self.door.at, alone: self.alone.at, aside: self.aside.at, scale: 1.0, seat: seat(self.pull) };
        self.over = self.viewer.as_ref().and_then(|v| v.pick(&scene, self.size, at));
    }

    fn animate(&mut self, time: f32) {
        let firm = if self.held { HAND } else { FLIGHT };
        self.target.iter_mut().for_each(|g| g.step(firm, time));
        [&mut self.around, &mut self.above, &mut self.distance].into_iter().for_each(|g| g.step(firm, time));
        let inside = self.focus.is_some_and(|f| f.inside());
        self.door.to = f32::from(u8::from(inside || self.open));
        self.door.step(4.6, time);
        self.pull_chip(time);
        // Primeiro a porta abre; aí o resto sai de cena.
        let alone = self.focus.is_some() && (!inside || self.door.at > 0.4);
        self.alone.to = f32::from(u8::from(alone));
        self.alone.step(7.0, time);
        self.aside.to = if self.focus.is_some() && !self.folded { ASIDE } else { 0.0 };
        self.aside.step(FLIGHT, time);
        let blocked = (inside || self.open) && self.door.at > 0.5 && door_blocks(&self.camera(), self.door.at);
        // Com o mouse no soquete da placa-mãe, o processador aparece no lugar dele.
        let seated = self.mouse.is_some() && self.on_socket();
        // Ele sai com a placa-mãe ainda à vista, e na volta entra no soquete antes de sumir.
        let chip = self.focus.is_some_and(|f| f.shows(CHIP));
        let (leaving, back) = (chip && self.pull < BOARD_GONE_AT, !chip && self.pull > 0.0);
        let board = item_of(BOARD).map(Focus::item).filter(|_| leaving);
        // Os pentes aparecem nos encaixes da placa-mãe, e inteiros com o mouse em cima. Com o processador saindo, eles o tapariam.
        let slots = self.focus.is_some_and(|f| f.shows(BOARD));
        let touched = self.mouse.is_some() && self.stick().is_some();
        if let Some(viewer) = &self.viewer {
            for (piece, (seen, light)) in viewer.pieces().iter().zip(&mut self.seen) {
                // A porta fica aberta do lado, à vista; só some se a câmera passar para trás dela.
                let mine = self.focus.is_none_or(|f| f.shows(&piece.name)) || (seated || back) && piece.name == CHIP || board.is_some_and(|b| b.shows(&piece.name));
                let gone = alone && !mine || piece.name == "porta" && blocked;
                seen.to = if slots && alone && is_stick(&piece.name) && !touched { GHOST } else { f32::from(u8::from(!gone || slots && is_stick(&piece.name))) };
                seen.step(7.0, time);
                // Ele apareceu ou sumiu com o mouse parado: quem está embaixo mudou. Com os pentes só saindo de cena não importa, e cada
                // conferência espera a placa de vídeo.
                self.asked |= (piece.name == CHIP || slots && is_stick(&piece.name)) && seen.moving(0.01) && self.mouse.is_some();
                light.to = if mine { 1.0 } else { 0.62 };
                light.step(6.0, time);
            }
        }
        self.spin = (self.spin + SPIN * time).fract();
    }

    /// Anda com a saída do processador, ou com a volta dele ao soquete.
    fn pull_chip(&mut self, time: f32) {
        let before = self.pull;
        if self.focus.is_some_and(|f| f.shows(CHIP)) {
            self.pull = (before + time).min(PULLED);
            // Já solto, a câmera vai para onde se olha para ele. Quem pegou o mouse no meio do caminho fica onde está.
            if before < CLOSER_AT && self.pull >= CLOSER_AT && !self.held {
                self.fly(self.focus.map_or(WHOLE, |f| f.camera()));
            }
        } else {
            self.pull = (before - time * 2.2).max(0.0);
        }
    }

    /// O processador está no caminho entre o soquete e o lugar dele.
    fn pulling(&self) -> bool {
        self.pull > 0.0 && self.pull < PULLED
    }

    /// A vista está mudando: pede quadros no ritmo da tela.
    pub fn moving(&self) -> bool {
        self.pulling() || self.around.moving(0.02) || self.above.moving(0.02) || self.distance.moving(0.0004) || self.target.iter().any(|g| g.moving(0.1)) || self.door.moving(0.002) || self.alone.moving(0.004) || self.aside.moving(0.001) || self.asked
    }

    fn shine(&mut self, config: &Config, leds: &[(u32, Vec<Color>)]) {
        for (at, name) in LAMP_NAMES.iter().enumerate() {
            let part = config.parts.iter().find(|p| piece_of(config, p) == Some(name));
            let line = part.and_then(|p| leds.iter().find(|(id, _)| *id == p.id)).map(|(_, l)| l.as_slice()).filter(|l| !l.is_empty());
            let ring = at < 12;
            for (i, to) in self.leds[at].iter_mut().enumerate() {
                *to = line.map_or(BLACK, |l| near(l, (i as f32 + 0.5) / LEDS as f32, ring));
            }
        }
    }

    /// Onde um ponto do mundo está na imagem, em pixels.
    fn spot(&self, p: V3) -> Option<(f32, f32)> {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        self.camera().seen(p, w / h).map(|at| ((at[0] + self.aside.at / 2.0) * w, at[1] * h))
    }

    /// A ventoinha do radiador mais perto do último ponto procurado.
    fn cooler_fan(&self) -> &'static str {
        let gap = |p: V3| self.spot(p).map_or(f32::MAX, |at| (at.0 - self.found.0).hypot(at.1 - self.found.1));
        COOLER.iter().min_by(|a, b| gap(a.1).total_cmp(&gap(b.1))).map_or("radiador-2", |(name, _)| name)
    }

    /// Com a placa-mãe sozinha na tela, o último ponto procurado cai no soquete.
    fn on_socket(&self) -> bool {
        if !self.focus.is_some_and(|f| f.shows(BOARD)) {
            return false;
        }
        let over = self.over.and_then(|i| self.viewer.as_ref()?.pieces().get(i)).map(|p| whole(&p.name));
        if over != Some(BOARD) {
            return over == Some(CHIP);
        }
        self.within(SOCKET)
    }

    /// O último ponto procurado cai dentro destes quatro cantos.
    fn within(&self, corners: [V3; 4]) -> bool {
        let Some(corners) = corners.iter().map(|p| self.spot(*p)).collect::<Option<Vec<_>>>() else { return false };
        // De frente, os quatro lados deixam o ponto à direita deles. Por trás da placa eles se invertem, e nada acontece.
        (0..4).all(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            (b.0 - a.0) * (self.found.1 - a.1) - (b.1 - a.1) * (self.found.0 - a.0) > 0.0
        })
    }

    /// Na placa-mãe, o pente sob o mouse. No vão entre dois deles vale o mais perto: os quatro são um alvo só.
    fn stick(&self) -> Option<&str> {
        if !self.focus.is_some_and(|f| f.shows(BOARD)) {
            return None;
        }
        let pieces = self.viewer.as_ref()?.pieces();
        let over = pieces.get(self.over?)?.name.as_str();
        if is_stick(over) {
            return Some(over);
        }
        let front = |p: &&Piece| [p.low, [p.high[0], p.low[1], p.high[2]]];
        let sticks: Vec<&Piece> = pieces.iter().filter(|p| is_stick(&p.name)).collect();
        let edge = |axis: usize, end: usize| sticks.iter().map(|p| front(p)[end][axis]).fold(if end == 0 { f32::MAX } else { f32::MIN }, if end == 0 { f32::min } else { f32::max });
        let (left, right, low, high, y) = (edge(0, 0), edge(0, 1), edge(2, 0), edge(2, 1), sticks.first()?.low[1]);
        if whole(over) != BOARD || !self.within([[left, y, high], [right, y, high], [right, y, low], [left, y, low]]) {
            return None;
        }
        let gap = |p: &Piece| self.spot([(p.low[0] + p.high[0]) / 2.0, y, (low + high) / 2.0]).map_or(f32::MAX, |at| (at.0 - self.found.0).abs());
        sticks.into_iter().min_by(|a, b| gap(a).total_cmp(&gap(b))).map(|p| p.name.as_str())
    }

    /// Que peça está sob o mouse, desde o último quadro.
    pub fn under(&self, config: &Config) -> Option<Under> {
        if self.on_socket() {
            return item_of(CHIP).map(Under::Item);
        }
        let piece = match self.stick() {
            Some(stick) => stick,
            None => self.viewer.as_ref()?.pieces().get(self.over?)?.name.as_str(),
        };
        // De cima só se vê o radiador: vale a ventoinha que está embaixo do mouse.
        let name = match whole(piece) {
            "radiador" => self.cooler_fan(),
            n => n,
        };
        if let Some(part) = config.parts.iter().find(|p| piece_of(config, p) == Some(name)) {
            return Some(Under::Part(part.id));
        }
        // O gabinete em si não entra: um clique ao lado de uma peça é para soltar a escolha.
        item_of(name).filter(|at| *at > 0).map(Under::Item)
    }

    /// O quadro de agora. `leds` são os LEDs de cada peça, já com o brilho; `chosen`, as peças contornadas.
    pub fn draw(&mut self, config: &Config, leds: &[(u32, Vec<Color>)], chosen: &[u32], size: (u32, u32), scale: f32) -> Option<Image> {
        let now = Instant::now();
        let time = self.last.replace(now).map_or(0.0, |l| (now - l).as_secs_f32().min(0.1));
        // Mudou o tamanho da janela: o que era do outro não serve mais.
        if std::mem::replace(&mut self.size, size) != size {
            self.rest();
            self.last = Some(now);
        }
        self.viewer()?;
        self.animate(time);
        self.shine(config, leds);
        let marked: Vec<&str> = config.parts.iter().filter(|p| chosen.contains(&p.id)).filter_map(|p| piece_of(config, p)).collect();
        for ((piece, mood), (seen, light)) in self.viewer.as_ref()?.pieces().iter().zip(&mut self.moods).zip(&self.seen) {
            *mood = Mood { shown: tidy(seen.at), light: light.at, marked: f32::from(u8::from(marked.contains(&whole(&piece.name)))) };
        }
        // Com a câmera andando, a peça sob o mouse muda sozinha. Cada conferência espera a placa: uma a cada quatro quadros basta,
        // e mais uma quando a câmera para.
        self.frames = self.frames.wrapping_add(1);
        let asked = std::mem::take(&mut self.asked);
        let flying = self.moving();
        let landed = std::mem::replace(&mut self.flying, flying) && !flying;
        if asked || landed || flying && self.frames.is_multiple_of(4) {
            match self.mouse {
                Some(at) => self.find(at),
                None => self.over = None,
            }
        }
        // O contorno de quem está sob o mouse. Sozinho na tela, o componente não precisa dele.
        let viewer = self.viewer.as_ref()?;
        let over = self.over.and_then(|i| viewer.pieces().get(i)).map(|p| p.name.as_str());
        let wanted = match self.under(config) {
            Some(Under::Part(id)) => config.part(id).and_then(|p| piece_of(config, p)),
            Some(Under::Item(_)) => over,
            None => None,
        };
        if let Some(name) = wanted.filter(|n| self.focus.is_none_or(|f| !f.shows(n) || item_of(n) != Some(f.item))) {
            for (piece, mood) in viewer.pieces().iter().zip(&mut self.moods) {
                if whole(&piece.name) == name {
                    mood.marked = 1.0;
                }
            }
        }
        let scene = Scene { camera: self.camera(), back: BACK, leds: &self.leds, pieces: &self.moods, spin: self.spin, door: self.door.at, alone: self.alone.at, aside: self.aside.at, scale, seat: seat(self.pull) };
        // Pedir e zerar 1 MB novo a cada quadro custa quase tanto quanto desenhar nele.
        let old = if self.sheets.len() > 1 { Some(self.sheets.remove(0)) } else { None };
        let mut picture = old.filter(|s| (s.width(), s.height()) == size).unwrap_or_else(|| SharedPixelBuffer::new(size.0, size.1));
        let done = self.viewer.as_mut()?.stream(MAIN, &scene, size, bytes(picture.make_mut_slice()));
        if done.is_err() {
            // A placa de vídeo foi embora (driver atualizado, suspensão): o próximo quadro começa de novo.
            self.viewer = None;
            return None;
        }
        self.sheets.push(picture.clone());
        Some(Image::from_rgb8(picture))
    }

    /// O gabinete inteiro com outras luzes, para os cartões de preset e os exemplos do carrossel. Cada um tem o seu `slot`.
    pub fn portrait(&mut self, slot: usize, config: &Config, leds: &[(u32, Vec<Color>)], size: (u32, u32), distance: f32) -> Option<Image> {
        self.viewer()?;
        self.shine(config, leds);
        let camera = Camera { distance, ..WHOLE };
        let scene = Scene { camera, back: BACK, leds: &self.leds, pieces: &[Mood::default(); PIECES], spin: 0.0, door: 0.0, alone: 0.0, aside: 0.0, scale: 1.0, seat: Seat::default() };
        let mut picture = SharedPixelBuffer::<Rgb8Pixel>::new(size.0, size.1);
        self.viewer.as_mut()?.stream(PORTRAITS + slot, &scene, size, bytes(picture.make_mut_slice())).ok()?;
        Some(Image::from_rgb8(picture))
    }

    /// O gabinete na faixa larga da tela de atualização: mais de perto, à direita das letras, girando devagar de um lado para o
    /// outro.
    pub fn hero(&mut self, config: &Config, leds: &[(u32, Vec<Color>)], size: (u32, u32), time: f64) -> Option<Image> {
        self.viewer()?;
        self.shine(config, leds);
        let camera = Camera { target: [0.0, 0.0, 214.0], around: 36.0 + 15.0 * (time * 0.42).sin() as f32, above: 8.0, distance: 1230.0 };
        let spin = (time * f64::from(SPIN)).fract() as f32;
        let scene = Scene { camera, back: HERO_BACK, leds: &self.leds, pieces: &[Mood::default(); PIECES], spin, door: 0.0, alone: 0.0, aside: 0.44, scale: 1.0, seat: Seat::default() };
        let mut picture = SharedPixelBuffer::<Rgb8Pixel>::new(size.0, size.1);
        self.viewer.as_mut()?.stream(HERO, &scene, size, bytes(picture.make_mut_slice())).ok()?;
        Some(Image::from_rgb8(picture))
    }

    /// Devolve a placa de vídeo. Antes de o programa sair, e não durante.
    pub fn close(&mut self) {
        if let Some(opening) = self.opening.take() {
            let _ = opening.join();
        }
        (self.viewer, self.broken) = (None, true);
    }

    /// Longe das páginas com o gabinete, a memória de vídeo do tamanho da janela é devolvida.
    pub fn rest(&mut self) {
        self.last = None;
        self.sheets.clear();
        if let Some(viewer) = &mut self.viewer {
            viewer.rest();
        }
    }
}

/// Quase inteira é inteira: sem isto, a peça ficaria com um chuvisco até a animação acabar de vez.
fn tidy(seen: f32) -> f32 {
    if seen > 0.985 {
        1.0
    } else if seen < 0.015 {
        0.0
    } else {
        seen
    }
}

fn bytes(pixels: &mut [Rgb8Pixel]) -> &mut [[u8; 3]] {
    // `Rgb8Pixel` é `repr(C)` com os três bytes nesta ordem.
    const { assert!(size_of::<Rgb8Pixel>() == 3) };
    unsafe { std::slice::from_raw_parts_mut(pixels.as_mut_ptr().cast(), pixels.len()) }
}

/// A cor na altura `turn` da fila, passando de um LED para o outro. No anel, o último encosta no primeiro.
fn near(leds: &[Color], turn: f32, ring: bool) -> Color {
    let n = leds.len();
    let at = turn * n as f32 - 0.5;
    let (low, k) = (at.floor(), at - at.floor());
    let pick = |i: f32| if ring { leds[(i as i64).rem_euclid(n as i64) as usize] } else { leds[(i.max(0.0) as usize).min(n - 1)] };
    mix(pick(low), pick(low + 1.0), k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rgb_core::{Live, State};

    fn full() -> Config {
        let mut c = Config::default();
        c.match_state(&State { sticks: vec![8; 4], graphics: 3, ..State::default() });
        c
    }

    fn lights(c: &Config) -> Vec<(u32, Vec<Color>)> {
        let mut leds = Vec::new();
        c.play(3.0, &Live::default(), |p, l| leds.push((p.id, l.to_vec())));
        leds
    }

    #[test]
    fn toda_peca_com_luz_tem_lugar_no_modelo_e_uma_vista_propria() {
        let c = full();
        let mut names: Vec<&str> = c.parts.iter().map(|p| piece_of(&c, p).unwrap()).collect();
        assert!(names.iter().all(|n| Focus::on(n).is_some()));
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), LAMPS);
    }

    #[test]
    fn o_clique_acha_a_peca_em_foco() {
        let c = full();
        let leds = lights(&c);
        let size = (640, 420);
        let mut bad = Vec::new();
        for part in &c.parts {
            let mut stage = Stage::default();
            let name = piece_of(&c, part).unwrap();
            stage.enter(name);
            // Dá o tempo do voo de uma vez: a mola não passa do ponto.
            stage.draw(&c, &leds, &[], size, 1.0).expect("sem 3D nesta máquina");
            (0..40).for_each(|_| stage.animate(0.1));
            assert!(!stage.around.moving(0.02) && !stage.distance.moving(0.0004));
            stage.draw(&c, &leds, &[], size, 1.0).unwrap();
            // Em volta do meio da peça: o miolo da ventoinha às vezes fica atrás de um tubo.
            let piece = stage.viewer.as_ref().unwrap().pieces().iter().find(|p| p.name == name).unwrap();
            let mut middle: V3 = std::array::from_fn(|i| (piece.low[i] + piece.high[i]) / 2.0);
            // Dos pentes, lado a lado, o que se vê é a barra de luz da frente.
            if name.starts_with("memoria") {
                middle[1] = piece.low[1];
            }
            let center = stage.spot(middle).unwrap();
            let found = (0..25).any(|i| {
                let (x, y) = ((i % 5) as f32 - 2.0, (i / 5) as f32 - 2.0);
                stage.find((center.0 + x * 14.0, center.1 + y * 14.0));
                stage.under(&c) == Some(Under::Part(part.id))
            });
            if !found { eprintln!("{name}: {center:?}"); bad.push(name); }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn o_processador_se_alcanca_pelo_soquete_da_placa_mae() {
        let c = full();
        let leds = lights(&c);
        let size = (640, 420);
        let mut stage = Stage::default();
        let settle = |stage: &mut Stage| {
            stage.draw(&c, &leds, &[], size, 1.0).expect("sem 3D nesta máquina");
            (0..40).for_each(|_| stage.animate(0.1));
            stage.draw(&c, &leds, &[], size, 1.0).unwrap();
        };
        let chip = item_of(CHIP).map(Under::Item);
        stage.enter(BOARD);
        settle(&mut stage);
        let socket = stage.spot([-106.2, 64.0, 331.0]).unwrap();
        // Um clique sem o mouse ter passado por ali já vale.
        stage.find(socket);
        assert_eq!(stage.under(&c), chip);
        // Com o mouse parado no soquete, o processador aparece no lugar dele, e continua sendo dele o clique.
        stage.point(Some(socket));
        settle(&mut stage);
        let at = stage.viewer.as_ref().unwrap().pieces().iter().position(|p| p.name == CHIP).unwrap();
        assert!(stage.over == Some(at) && stage.seen[at].0.at > 0.98);
        assert_eq!(stage.under(&c), chip);
        // Ao lado, na própria placa, não.
        let beside = stage.spot([-106.2, 70.0, 270.0]).unwrap();
        stage.point(Some(beside));
        settle(&mut stage);
        assert!(stage.seen[at].0.at < 0.02);
        assert_ne!(stage.under(&c), chip);
        // Por trás da placa o soquete não se vê, e o lugar dele não responde.
        stage.around.at += 180.0;
        stage.around.to = stage.around.at;
        settle(&mut stage);
        let behind = stage.spot([-106.2, 64.0, 331.0]).unwrap();
        stage.point(Some(behind));
        stage.find(behind);
        assert_ne!(stage.under(&c), chip);
    }

    /// Vai da placa-mãe ao processador, e devolve o palco parado na placa-mãe.
    fn at_board(c: &Config, size: (u32, u32)) -> Stage {
        let mut stage = Stage::default();
        stage.enter(BOARD);
        stage.draw(c, &[], &[], size, 1.0).expect("sem 3D nesta máquina");
        (0..40).for_each(|_| stage.animate(0.1));
        stage
    }

    fn shown(stage: &Stage, name: &str) -> f32 {
        let at = stage.viewer.as_ref().unwrap().pieces().iter().position(|p| p.name == name).unwrap();
        stage.seen[at].0.at
    }

    #[test]
    fn o_soquete_abre_antes_de_o_processador_sair() {
        let c = full();
        let mut stage = at_board(&c, (480, 320));
        assert_eq!(seat(stage.pull), Seat::default());
        stage.enter(CHIP);
        let (mut lever_up, mut time) = (0.0, 0.0);
        while stage.pull < PULLED {
            stage.animate(0.05);
            time += 0.05;
            let now = seat(stage.pull);
            // Com ele preso, a alavanca tem de subir quase toda antes; e a placa-mãe só some depois que ele se soltou.
            assert!(now.front < 0.5 || now.lever > 0.95, "saiu com a trava fechada: {now:?}");
            assert!(shown(&stage, BOARD) > 0.98 || now.back > OUT * 0.8);
            // Solta a beirada da frente, depois a de trás, vem inteiro e só então gira.
            assert!(now.back < 0.5 || now.front > LOOSE * 0.95, "soltou as duas de uma vez: {now:?}");
            assert!(now.front < LOOSE + 0.5 || now.front - now.back < 0.5, "saiu torto: {now:?}");
            assert!(now.turn < 0.01 || now.back > OUT * 0.95, "girou antes de sair: {now:?}");
            if now.lever > 0.99 && lever_up == 0.0 {
                lever_up = time;
            }
            assert!(time < 4.0);
        }
        assert!(lever_up > 0.5 && lever_up < 1.5);
        // No fim, ele está sozinho, de frente e no meio de onde se olha.
        (0..40).for_each(|_| stage.animate(0.1));
        let end = seat(stage.pull);
        assert!(end.front == OUT && end.back == OUT && end.turn == 1.0 && shown(&stage, BOARD) < 0.02 && shown(&stage, CHIP) > 0.98);
        assert!((stage.target[1].at - (65.0 - OUT)).abs() < 0.1 && !stage.moving());
        // Na volta ele entra no soquete, a alavanca abaixa e só então ele some.
        stage.enter(BOARD);
        while stage.pull > 0.0 {
            stage.animate(0.05);
            assert!(stage.pull == 0.0 || shown(&stage, CHIP) > 0.98);
        }
        (0..40).for_each(|_| stage.animate(0.1));
        assert!(shown(&stage, CHIP) < 0.02 && shown(&stage, BOARD) > 0.98 && !stage.moving());
    }

    #[test]
    fn da_placa_mae_se_chega_na_memoria_e_se_volta_para_ela() {
        let c = full();
        let mut stage = at_board(&c, (640, 420));
        // Meio transparentes, mas já dá para clicar.
        assert!((shown(&stage, "memoria-2") - GHOST).abs() < 0.01 && shown(&stage, BOARD) > 0.98 && shown(&stage, "bomba") < 0.02);
        stage.draw(&c, &[], &[], (640, 420), 1.0).unwrap();
        let sticks: Vec<_> = stage.viewer.as_ref().unwrap().pieces().iter().filter(|p| is_stick(&p.name)).map(|p| [(p.low[0] + p.high[0]) / 2.0, p.low[1], (p.low[2] + p.high[2]) / 2.0]).collect();
        let memory: Vec<u32> = c.parts.iter().filter(|p| p.kind == Kind::Memory).map(|p| p.id).collect();
        assert_eq!(sticks.len(), 4);
        for at in sticks {
            let spot = stage.spot(at).unwrap();
            stage.find(spot);
            assert!(matches!(stage.under(&c), Some(Under::Part(id)) if memory.contains(&id)), "{:?}", stage.under(&c));
            // Com o mouse em cima, ficam inteiros.
            stage.point(Some(spot));
            (0..40).for_each(|_| stage.animate(0.1));
            assert!(shown(&stage, "memoria-1") > 0.98);
        }
        // De uma ponta à outra dos quatro, sem buraco nos vãos. Ao lado deles, não.
        let ends = ["memoria-1", "memoria-4"].map(|n| {
            let p = stage.viewer.as_ref().unwrap().pieces().iter().find(|p| p.name == n).unwrap();
            stage.spot([(p.low[0] + p.high[0]) / 2.0, p.low[1], (p.low[2] + p.high[2]) / 2.0]).unwrap()
        });
        for x in ends[0].0 as i32..ends[1].0 as i32 {
            stage.find((x as f32, ends[0].1));
            assert!(matches!(stage.under(&c), Some(Under::Part(id)) if memory.contains(&id)), "vão em {x}");
        }
        stage.find((ends[1].0 + 40.0, ends[1].1));
        assert!(!matches!(stage.under(&c), Some(Under::Part(_))));
        stage.enter("memoria-2");
        assert_eq!(stage.home(), Focus::on(BOARD));
        // De um pente para o outro, o caminho de volta continua o mesmo.
        stage.enter("memoria-3");
        assert_eq!(stage.home(), Focus::on(BOARD));
        // Pelo gabinete, volta-se para ele.
        stage.leave();
        stage.enter("memoria-2");
        assert_eq!(stage.home(), None);
    }

    #[test]
    fn vindo_de_outra_peca_o_processador_ja_aparece_fora_do_soquete() {
        let mut stage = Stage::default();
        stage.enter("memoria-1");
        (0..40).for_each(|_| stage.animate(0.1));
        stage.enter(CHIP);
        assert_eq!(stage.pull, PULLED);
        // Trocar de ideia no meio do caminho não trava nem pula: a câmera chega onde tem de chegar.
        stage.enter(BOARD);
        (0..3).for_each(|_| stage.animate(0.05));
        stage.enter(CHIP);
        (0..80).for_each(|_| stage.animate(0.1));
        assert!((stage.target[1].at - (65.0 - OUT)).abs() < 0.1 && stage.pull == PULLED);
    }

    /// Não confere nada: grava os quadros da saída do processador, para olhar. QUADROS=<pasta> cargo test quadros -- --ignored
    #[test]
    #[ignore = "só grava fotos"]
    fn quadros_da_saida_do_processador() {
        let folder = std::env::var("QUADROS").unwrap();
        let (c, size) = (full(), (860, 420));
        let (mut stage, leds) = (at_board(&c, size), lights(&c));
        // Antes, a placa-mãe parada: com os pentes transparentes e com o mouse neles.
        for i in 0..82 {
            if i == 1 {
                stage.point(stage.spot([-32.0, 40.0, 330.0]));
                stage.draw(&c, &leds, &[], size, 1.0).unwrap();
                (0..30).for_each(|_| stage.animate(0.1));
            }
            if i == 2 {
                stage.point(None);
                stage.enter(CHIP);
            }
            stage.last = None;
            stage.draw(&c, &leds, &[], size, 1.0).unwrap();
            let picture = stage.draw(&c, &leds, &[], size, 1.0).unwrap().to_rgb8().unwrap();
            let bytes: Vec<u8> = picture.as_slice().iter().flat_map(|p| [p.r, p.g, p.b]).collect();
            let mut file = format!("P6 {} {} 255\n", size.0, size.1).into_bytes();
            file.extend(bytes);
            std::fs::write(format!("{folder}/q{i:02}.ppm"), file).unwrap();
            stage.animate(0.05);
        }
    }

    #[test]
    fn de_cima_se_alcanca_cada_ventoinha_do_radiador() {
        let c = full();
        let (size, leds) = ((900, 500), lights(&c));
        let mut stage = Stage::default();
        for around in [0.0, 45.0, 130.0, -90.0] {
            stage.fly(Camera { around, above: 80.0, ..WHOLE });
            stage.draw(&c, &leds, &[], size, 1.0).expect("sem 3D nesta máquina");
            (0..60).for_each(|_| stage.animate(0.1));
            for (i, x) in [-134.0, -13.0, 108.0].into_iter().enumerate() {
                let at = stage.camera().seen([x, -28.0, 455.0], 1.8).unwrap();
                stage.find((at[0] * 900.0, at[1] * 500.0));
                let Some(Under::Part(id)) = stage.under(&c) else { panic!("{around}: nada em {x}") };
                assert_eq!(piece_of(&c, c.part(id).unwrap()), Some(["radiador-1", "radiador-2", "radiador-3"][i]));
            }
        }
    }

    #[test]
    fn o_componente_fica_sozinho_e_o_resto_volta_depois() {
        let c = full();
        let (size, leds) = ((900, 700), lights(&c));
        let mut stage = Stage::default();
        stage.fly(Camera { around: 0.0, above: 4.0, ..WHOLE });
        stage.draw(&c, &leds, &[], size, 1.0).expect("sem 3D nesta máquina");
        (0..60).for_each(|_| stage.animate(0.1));
        let see = |stage: &mut Stage, p: V3| {
            let at = stage.spot(p).unwrap();
            stage.find(at);
            stage.under(&c)
        };
        let supply = item_of("fonte").unwrap();
        // Pelo vidro fechado, na plaqueta; ao lado da janela é a cobertura, que não é nada.
        assert_eq!(see(&mut stage, [-183.0, -78.0, 45.0]), Some(Under::Item(supply)));
        assert_eq!(see(&mut stage, [-40.0, -97.0, 45.0]), None);
        for item in 0..ITEMS.len() {
            stage.go(Focus::item(item));
            (0..80).for_each(|_| stage.animate(0.1));
            stage.draw(&c, &leds, &[], size, 1.0).unwrap();
            let focus = stage.focus().unwrap();
            assert!(stage.alone.at > 0.99);
            let wrong: Vec<&str> = stage.viewer.as_ref().unwrap().pieces().iter().zip(&stage.moods).filter(|(p, m)| (m.shown > 0.6) != focus.shows(&p.name) && p.name != "porta").map(|(p, _)| p.name.as_str()).collect();
            assert!(wrong.is_empty(), "{}: {wrong:?}", ITEMS[item].name);
            // Cabe na tela e não fica embaixo da ficha.
            let at = stage.spot(focus.camera().target).unwrap();
            assert!((500.0..700.0).contains(&at.0) && (250.0..450.0).contains(&at.1), "{at:?}");
        }
        stage.leave();
        (0..80).for_each(|_| stage.animate(0.1));
        stage.draw(&c, &leds, &[], size, 1.0).unwrap();
        assert!(stage.moods.iter().all(|m| m.shown == 1.0) && stage.alone.at < 0.01);
    }

    #[test]
    fn as_setas_passam_por_todos_e_voltam_ao_primeiro() {
        let mut stage = Stage::default();
        stage.turn(1);
        let first = stage.focus();
        (0..ITEMS.len()).for_each(|_| stage.turn(1));
        assert_eq!(stage.focus(), first);
        stage.turn(-1);
        assert_eq!(stage.focus().unwrap().item, ITEMS.len() - 1);
    }

    #[test]
    fn a_porta_aberta_so_some_quando_taparia_a_vista() {
        let pump = Camera { target: [-92.0, 6.0, 326.0], around: -45.0, above: 6.0, distance: 900.0 };
        assert!(door_blocks(&pump, 1.0));
        assert!(!door_blocks(&Camera { around: 70.0, ..pump }, 1.0));
    }

    #[test]
    fn cada_peca_acende_com_a_cor_dela_e_nao_com_a_de_outra() {
        let c = full();
        let size = (640, 420);
        for part in &c.parts {
            let (mut stage, name) = (Stage::default(), piece_of(&c, part).unwrap());
            let leds = vec![(part.id, vec![[0.0, 1.0, 0.0]; 8])];
            stage.enter(name);
            stage.draw(&c, &leds, &[], size, 1.0).expect("sem 3D nesta máquina");
            (0..40).for_each(|_| stage.animate(0.1));
            stage.draw(&c, &leds, &[], size, 1.0).unwrap();
            // A imagem entregue é a do desenho anterior.
            let picture = stage.draw(&c, &leds, &[], size, 1.0).unwrap().to_rgb8().unwrap();
            // Os pontos mais verdes têm que ser dela.
            let mut green: Vec<(u8, usize)> = picture.as_slice().iter().enumerate().map(|(i, p)| (p.g.saturating_sub(p.r), i)).collect();
            green.sort_unstable_by(|a, b| b.cmp(a));
            let mine = green.iter().take(40).filter(|(power, i)| {
                stage.find(((i % size.0 as usize) as f32, (i / size.0 as usize) as f32));
                *power > 60 && stage.under(&c) == Some(Under::Part(part.id))
            });
            assert!(mine.count() > 25, "{name}: {:?}", &green[..3]);
        }
    }

    #[test]
    fn a_luz_de_uma_peca_aparece_e_o_apagado_e_escuro() {
        let c = full();
        let mut stage = Stage::default();
        let bright = |stage: &mut Stage, leds: &[(u32, Vec<Color>)]| {
            stage.draw(&c, leds, &[], (480, 320), 1.0).expect("sem 3D nesta máquina");
            let image = stage.draw(&c, leds, &[], (480, 320), 1.0).unwrap();
            image.to_rgb8().unwrap().as_slice().iter().map(|p| u64::from(p.r.max(p.g).max(p.b))).sum::<u64>()
        };
        let dark = bright(&mut stage, &[]);
        assert!(bright(&mut stage, &lights(&c)) > dark + dark / 10);
    }

    #[test]
    fn girar_e_aproximar_ficam_dentro_do_limite_e_voltar_leva_ao_comeco() {
        let mut stage = Stage::default();
        assert!(!stage.away());
        stage.drag(500.0, 5000.0);
        stage.zoom(1e6);
        assert!(stage.away() && stage.above.to <= 84.0 && stage.distance.to.exp() > 500.0);
        (0..30).for_each(|_| stage.animate(0.1));
        stage.leave();
        assert!((stage.around.to - stage.around.at).abs() <= 180.0 && !stage.away());
    }
}
