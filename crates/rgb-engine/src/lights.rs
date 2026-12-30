//! A thread das luzes. Tudo parado: manda a cor e dorme, só repetindo de vez em quando. Efeito animado: até 60 quadros por segundo.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use rgb_core::color::to_led;
use rgb_core::state::FIND_ALL;
use rgb_core::config::{FADE, STRIPS};
use rgb_core::memory::Hello;
use rgb_core::state::Fan;
use rgb_core::{Color, Config, Effect, Group, Kind, Live, State, now};
use rgb_core::Order as Places;
use rgb_hw::Board;
use rgb_hw::sense::{self, Graphics as Heat, Processor, Sound};

use crate::graphics::Graphics;
use crate::memory::Memory;

const FRAME: Duration = Duration::from_micros(16_667);
/// Sem o controlador, ou depois de ele recusar um comando, tenta de novo neste intervalo.
const RETRY: Duration = Duration::from_secs(2);
/// As saídas da placa que não são conector de fita endereçável. A que a pessoa não disse que usa fica apagada.
const PLAIN_MASK: u8 = 0b1001_1111;
/// Nelas a cor vai saída por saída, e o chip a segura: 15 vezes por segundo bastam para a fita inteira mudar de cor macia.
const PLAIN_FRAME: Duration = Duration::from_millis(66);
/// Quanto esperar a memória e a placa de vídeo apagarem antes de o PC dormir. O Windows dá 2 segundos.
const LIGHTS_OUT: Duration = Duration::from_millis(900);
/// De quanto em quanto o quadro vai inteiro, mesmo sem mudança: se um cabo perdeu um pedaço, ele se conserta.
const REFRESH: Duration = Duration::from_secs(2);
/// Quanto tempo a peça procurada pisca, e por quanto tempo as cores de montagem ficam se a janela sumir sem avisar.
const FINDING: Duration = Duration::from_secs(4);
const SETTING_UP: Duration = Duration::from_secs(30);
/// Quanto tempo a cor de teste espera a resposta da pessoa.
const ASKING: Duration = Duration::from_secs(90);
/// Num controlador que repete, o desenho de uma peça se repete até aqui: uma faixa mais comprida não fica apagada no fim.
const REPEAT: usize = 60;

pub enum Order {
    Play(Config),
    /// O que a janela pediu para achar: uma peça, todas (`FIND_ALL`) ou nada (0).
    Find(usize),
    /// Acende só um dos três bytes de cor nas saídas desta peça (0 termina).
    Raw(u32, usize),
    /// O que o ajudante contou, ou nada se ele não está.
    Helper(Option<Hello>),
    /// A última medida das ventoinhas; nada se esta placa-mãe não deixa mexer nelas.
    Fan(Option<Fan>),
    /// A janela está mostrando a velocidade das ventoinhas.
    Look,
    /// Quantas zonas de luz a placa de vídeo tem.
    Graphics(u8),
    /// O ajudante da memória foi instalado ou tirado.
    Memory,
    /// O monitor ligou ou desligou.
    Screen(bool),
    /// O PC vai dormir: apaga tudo e avisa quando a luz já saiu.
    Sleep(Sender<()>),
    /// O PC voltou da suspensão: os chips podem ter esquecido tudo.
    Reopen,
    /// `shutdown`: é o PC que está desligando.
    Quit { shutdown: bool },
}

pub fn start(config: Config) -> (Sender<Order>, std::thread::JoinHandle<()>) {
    let (tx, rx) = channel();
    let (memory, card) = (Memory::start(tx.clone()), Graphics::start(tx.clone()));
    let thread = std::thread::spawn(move || {
        let lights = Lights {
            board: None,
            memory,
            card,
            zones: 0,
            helper: None,
            fan: None,
            screen: true,
            asleep: false,
            riding: None,
            before: None,
            config,
            drawn: Instant::now(),
            state: None,
            refreshed: Instant::now(),
            finding: None,
            raw: None,
            plain: Vec::new(),
            plain_at: None,
            live: Live::default(),
            sound: Sound::default(),
            processor: Processor::default(),
            heat: Heat::default(),
        };
        lights.run(&rx);
    });
    (tx, thread)
}

struct Lights {
    board: Option<Board>,
    memory: Memory,
    card: Graphics,
    /// Zonas de luz da placa de vídeo.
    zones: usize,
    helper: Option<Hello>,
    fan: Option<Fan>,
    screen: bool,
    asleep: bool,
    /// O preset da vez no carrossel.
    riding: Option<usize>,
    /// O que estava nas luzes antes da troca, e quando ela começou.
    before: Option<(Vec<Group>, f64)>,
    config: Config,
    drawn: Instant,
    state: Option<State>,
    refreshed: Instant,
    finding: Option<(usize, Instant)>,
    /// A peça e o byte de cor do teste da ordem das cores.
    raw: Option<(u32, usize, Instant)>,
    /// A cor que cada saída de 12 V está segurando, e desde quando.
    plain: Vec<(u8, [u8; 3])>,
    plain_at: Option<Instant>,
    live: Live,
    sound: Sound,
    processor: Processor,
    heat: Heat,
}

/// O que cada aparelho recebe num quadro, já em bytes na ordem vermelho, verde, azul.
struct Frame {
    lines: [Vec<[u8; 3]>; 2],
    /// As saídas de 12 V em uso.
    plain: Vec<(u8, [u8; 3])>,
    sticks: Vec<[u8; 3]>,
    card: Vec<[u8; 3]>,
}

/// A ordem que o próprio chip diz ter.
fn chip_order(board: &Board, strip: usize) -> Places {
    Places::new(board.info.order[strip]).unwrap_or(Places::GRB)
}

impl Lights {
    fn run(mut self, orders: &Receiver<Order>) {
        self.connect();
        loop {
            let turn = self.config.next_turn(now()).map_or(REFRESH, Duration::from_secs_f64);
            let wait = if self.moving() { FRAME.saturating_sub(self.drawn.elapsed()) } else { REFRESH.min(turn) };
            match orders.recv_timeout(if self.board.is_none() && self.helper.is_none() && self.zones == 0 { RETRY } else { wait }) {
                Err(RecvTimeoutError::Timeout) => {
                    if self.board.is_none() && self.refreshed.elapsed() > RETRY {
                        self.connect();
                    }
                    self.draw();
                }
                Ok(Order::Play(config)) => {
                    self.config = config;
                    // Quem mexeu nas luzes quer ver o resultado na hora, sem passagem.
                    self.before = None;
                    self.riding = None;
                    self.asleep = false;
                    self.arrange();
                }
                Ok(Order::Find(what)) => {
                    let time = if what == FIND_ALL { SETTING_UP } else { FINDING };
                    self.finding = (what != 0).then(|| (what, Instant::now() + time));
                    self.arrange();
                }
                Ok(Order::Raw(part, byte)) => {
                    self.raw = (part != 0).then(|| (part, byte.min(2), Instant::now() + ASKING));
                    self.arrange();
                }
                Ok(Order::Helper(helper)) => {
                    self.helper = helper;
                    if self.helper.is_none() {
                        self.fan = None;
                    }
                    self.report();
                    self.arrange();
                }
                Ok(Order::Fan(fan)) => {
                    self.fan = fan;
                    self.report();
                }
                Ok(Order::Look) => self.memory.look(),
                Ok(Order::Graphics(zones)) => {
                    self.zones = usize::from(zones);
                    self.report();
                    self.arrange();
                }
                Ok(Order::Screen(on)) => {
                    self.screen = on;
                    self.asleep &= !on;
                    self.draw();
                }
                Ok(Order::Sleep(done)) => {
                    (self.asleep, self.finding, self.raw, self.plain_at) = (true, None, None, None);
                    self.draw();
                    let limit = Instant::now() + LIGHTS_OUT;
                    self.memory.flush(limit);
                    self.card.flush(limit);
                    let _ = done.send(());
                }
                Ok(Order::Memory) => self.memory.reconnect(),
                Ok(Order::Reopen) => {
                    self.asleep = false;
                    self.board = None;
                    self.connect();
                    self.memory.reconnect();
                    self.card.reopen();
                }
                Ok(Order::Quit { shutdown }) => return self.leave(shutdown),
                Err(RecvTimeoutError::Disconnected) => return self.leave(false),
            }
        }
    }

    fn leave(mut self, shutdown: bool) {
        self.settle(shutdown);
        self.memory.quit();
        self.card.quit();
    }

    fn sticks(&self) -> &[u8] {
        self.helper.as_ref().map_or(&[], |h| &h.sticks)
    }

    fn connect(&mut self) {
        self.board = Board::open().ok();
        self.report();
        self.arrange();
    }

    /// Conta à janela o que foi achado.
    fn report(&mut self) {
        let state = State {
            connected: self.board.is_some(),
            chip: self.board.as_ref().map(|b| b.info.name.clone()).unwrap_or_default(),
            memory: self.helper.is_some(),
            helper: self.helper.as_ref().map_or(0, |h| h.version),
            trouble: self.helper.as_ref().map(|h| h.trouble).unwrap_or_default(),
            fan: self.fan,
            sticks: self.sticks().to_vec(),
            graphics: self.zones as u8,
        };
        if self.state.as_ref() != Some(&state) {
            state.save();
            self.state = Some(state);
        }
    }

    /// Faz a parte com o controlador; se ele recusar, solta e tenta de novo depois.
    fn check(&mut self, part: impl FnOnce(&mut Lights, &mut Board) -> Result<(), rgb_hw::Error>) {
        if let Some(mut board) = self.board.take() {
            if part(self, &mut board).is_ok() {
                self.board = Some(board);
            } else {
                self.report();
            }
        }
    }

    fn moving(&self) -> bool {
        self.lit() && (self.config.animated() || self.before.is_some()) || self.finding.is_some_and(|(what, _)| what != FIND_ALL)
    }

    fn lit(&self) -> bool {
        self.config.on && !self.asleep && (self.screen || !self.config.rest_with_screen)
    }

    /// Troca de preset quando chega a vez do próximo.
    fn ride(&mut self) {
        let at = self.config.riding(now()).map(|(at, _)| at);
        if at == self.riding {
            return;
        }
        if let Some(at) = at {
            if self.riding.is_some() {
                self.before = Some((self.config.groups.clone(), now()));
            }
            self.config.wear(at);
        }
        self.riding = at;
    }

    /// Depois de mudar a configuração: prepara os conectores e pinta já o primeiro quadro.
    fn arrange(&mut self) {
        // A memória e a placa de vídeo entram na lista assim que aparecem; a janela faz a mesma conta e grava.
        if let Some(state) = &self.state {
            self.config.match_state(state);
        }
        self.memory.speed_up(self.config.boost);
        self.plain_at = None;
        self.check(|lights, board| {
            board.forget();
            board.hold(PLAIN_MASK & !lights.plain_mask(), [0; 3])?;
            board.led_counts([0, 1].map(|s| lights.length(s).max(1)))?;
            board.direct([true; 2])
        });
        self.draw();
    }

    /// As saídas de 12 V que têm uma fita, um bit por saída.
    fn plain_mask(&self) -> u8 {
        self.config.parts.iter().filter(|p| p.kind == Kind::Plain).fold(0, |mask, p| mask | 1 << p.first) & PLAIN_MASK
    }

    fn length(&self, strip: usize) -> usize {
        let line = self.config.line(strip);
        if self.config.mirrored { line.max(REPEAT) } else { line }
    }

    fn sense(&mut self, step: f32) {
        if self.config.listens() {
            self.live.sound.copy_within(..Live::PAST - 1, 1);
            self.live.sound[0] = self.sound.level(step);
        }
        if self.config.uses(|e| e == Effect::Processor) {
            self.live.processor = self.processor.load(step);
        }
        if self.config.uses(|e| e == Effect::Graphics) {
            self.live.graphics = self.heat.heat(step);
        }
        if self.config.uses(|e| e == Effect::GraphicsLoad) {
            self.live.graphics_load = self.heat.load(step);
        }
    }

    fn compose(&self) -> Frame {
        let time = now();
        let level = if self.finding.is_some() { 1.0 } else if self.lit() { self.config.glow(sense::hour()) } else { 0.0 };
        let mut frame = Frame {
            lines: [0, 1].map(|s| vec![[0; 3]; self.length(s)]),
            plain: Vec::new(),
            sticks: vec![[0; 3]; self.sticks().iter().map(|l| usize::from(*l)).sum()],
            card: vec![[0; 3]; self.zones],
        };
        let paint = |part: &rgb_core::Part, leds: &[Color]| {
            let shown: Vec<[u8; 3]> = match self.finding {
                None => leds.iter().map(|c| to_led(*c, level)).collect(),
                Some((FIND_ALL, _)) => vec![to_led(self.config.mark(part, 0).color(), 0.8); leds.len()],
                Some((id, _)) => {
                    let lit = id == part.id as usize && (time * 2.5).fract() < 0.6;
                    vec![if lit { [255; 3] } else { [0; 3] }; leds.len()]
                }
            };
            match part.kind {
                Kind::Board => {}
                Kind::Memory => {
                    let before: usize = self.sticks().iter().take(usize::from(part.first)).map(|l| usize::from(*l)).sum();
                    frame.sticks.iter_mut().skip(before).zip(&shown).for_each(|(to, c)| *to = *c);
                }
                Kind::Graphics => frame.card.iter_mut().zip(&shown).for_each(|(to, c)| *to = *c),
                Kind::Plain => frame.plain.push((part.first as u8, shown[0])),
                // Ao procurar uma peça, as outras que dividem os LEDs com ela não a apagam.
                _ if self.finding.is_some_and(|(id, _)| id != FIND_ALL) && shown[0] == [0; 3] => {}
                _ => {
                    for (s, line) in frame.lines.iter_mut().enumerate().filter(|(s, _)| part.port.covers(*s)) {
                        // No teste da montagem, cada conector tem a sua cor.
                        let shown = if self.finding.is_some_and(|(id, _)| id == FIND_ALL) { vec![to_led(self.config.mark(part, s).color(), 0.8); shown.len()] } else { shown.clone() };
                        let to = if self.config.mirrored { 0..self.length(s) } else { part.range() };
                        line.iter_mut().take(to.end).skip(to.start).zip(shown.iter().cycle()).for_each(|(to, c)| *to = *c);
                    }
                }
            }
        };
        match &self.before {
            Some((old, since)) => {
                let k = ((time - since) / FADE).clamp(0.0, 1.0) as f32;
                self.config.play_from(old, k * k * (3.0 - 2.0 * k), time, &self.live, paint);
            }
            None => self.config.play(time, &self.live, paint),
        }
        frame
    }

    /// A parte da memória e da placa de vídeo, que têm threads próprias.
    fn send(&self, frame: &Frame) {
        if !frame.sticks.is_empty() {
            self.memory.paint(frame.sticks.concat());
        }
        if !frame.card.is_empty() {
            self.card.paint(frame.card.clone());
        }
    }

    fn draw(&mut self) {
        let step = self.drawn.elapsed().as_secs_f32().min(0.2);
        self.drawn = Instant::now();
        if self.finding.take_if(|(_, until)| Instant::now() > *until).is_some() || self.raw.take_if(|(_, _, until)| Instant::now() > *until).is_some() {
            return self.arrange();
        }
        self.ride();
        self.before.take_if(|(_, since)| now() - *since > FADE);
        self.sense(step);
        let whole = self.refreshed.elapsed() >= REFRESH;
        if whole {
            self.refreshed = Instant::now();
        }
        let frame = self.compose();
        self.send(&frame);
        // No teste da ordem das cores, um byte só, sem ordem nenhuma, nas saídas da peça; as outras se apagam.
        let raw = self.raw.map(|(part, byte, _)| {
            let mut only = [0; 3];
            only[byte] = 255;
            (self.config.part(part).map(|p| p.outlets()).unwrap_or_default(), only)
        });
        let test = |outlet: u8| raw.as_ref().map(|(outlets, only)| if outlets.contains(&outlet) { *only } else { [0; 3] });
        self.check(|lights, board| {
            if whole {
                board.forget();
            }
            for (strip, line) in frame.lines.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
                let order = lights.config.orders.get(&STRIPS[strip]).copied().unwrap_or_else(|| chip_order(board, strip));
                let bytes: Vec<u8> = line.iter().flat_map(|rgb| test(STRIPS[strip]).unwrap_or_else(|| order.put(*rgb))).collect();
                board.frame(strip, &bytes)?;
            }
            let fresh = whole || lights.plain_at.is_none();
            if fresh || lights.plain_at.is_some_and(|at| at.elapsed() >= PLAIN_FRAME) {
                let plain: Vec<(u8, [u8; 3])> = frame.plain.iter().map(|(o, rgb)| (*o, test(*o).unwrap_or_else(|| lights.plain_bytes(*o, *rgb)))).collect();
                for (outlet, rgb) in plain.iter().filter(|p| fresh || !lights.plain.contains(p)) {
                    board.hold(1 << outlet, *rgb)?;
                }
                (lights.plain, lights.plain_at) = (plain, Some(Instant::now()));
            }
            Ok(())
        });
    }

    /// A cor de uma saída de 12 V na ordem em que a fita dela a espera.
    fn plain_bytes(&self, outlet: u8, rgb: [u8; 3]) -> [u8; 3] {
        self.config.orders.get(&outlet).map_or(rgb, |order| order.put(rgb))
    }

    /// Ao sair: a cor principal de cada conector fica acesa, segurada pelo próprio chip, em vez de o último quadro congelar.
    fn settle(&mut self, shutdown: bool) {
        self.finding = None;
        self.before = None;
        self.config.on &= !self.config.ends_dark(shutdown);
        let owns = self.config.own.clone();
        // O que já está parado fica como está: a memória e a placa de vídeo seguram o desenho inteiro.
        for g in self.config.groups.iter_mut().filter(|g| g.scene.own.is_some() || g.scene.effect.traits().animated) {
            let mut tune = g.scene.tune();
            tune.colors = vec![tune.colors.first().copied().unwrap_or(rgb_core::Rgb(255, 255, 255))];
            // De um efeito montado vale a cor da primeira camada.
            if let Some(own) = g.scene.own.take().and_then(|id| owns.iter().find(|o| o.id == id)) {
                tune.colors.clone_from(&own.layers[0].tune.colors);
            }
            g.scene.effect = Effect::Static;
            g.scene.set_tune(tune);
        }
        let frame = self.compose();
        self.send(&frame);
        self.check(|lights, board| {
            for (strip, line) in frame.lines.iter().enumerate() {
                // Na cor parada quem troca as cores de lugar é o chip, na ordem dele.
                let (chip, rgb) = (chip_order(board, strip), line.first().copied().unwrap_or([0; 3]));
                let order = lights.config.orders.get(&STRIPS[strip]).copied().unwrap_or(chip);
                board.hold(1 << STRIPS[strip], order.through(chip, rgb))?;
            }
            for (outlet, rgb) in &frame.plain {
                board.hold(1 << outlet, lights.plain_bytes(*outlet, *rgb))?;
            }
            board.hold(PLAIN_MASK & !lights.plain_mask(), [0; 3])?;
            board.direct([false; 2])
        });
    }
}
