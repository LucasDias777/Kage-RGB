//! Janela do Kage RGB. Ela edita o `config.json` e avisa o motor; fechada, não gasta nada, e as luzes seguem.

#![windows_subsystem = "windows"]

mod catalog;
mod files;
mod frame;
mod notes;
mod preview;
mod remote;
mod search;
mod single;
mod stage;
mod system;
mod toast;
mod update;
mod updates;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering as Memory};
use std::time::{Duration, Instant, SystemTime};

use rgb_core::color::{hsv, mix, scale};
use rgb_core::config::{FADE, FAVORITES, PLAIN, ThemeChoice, example};
use rgb_core::memory::{Trouble, VERSION, WITH_FANS};
use rgb_core::state::{FIND_ALL, MSG_FANS, MSG_FIND, MSG_ORDER, MSG_RELOAD};
use rgb_core::effect::Traits;
use rgb_core::release::LOOK_ARG;
use rgb_core::own::{Beat, Blend, COUNT, LAYERS, Motion, Shape};
use rgb_core::{Album, Color, Config, Effect, Family, Group, Kind, Layer, Live, Order, Own, Part, Port, Preset, Rgb, State, Tune, now};
use rgb_hw::sense::{Graphics, Processor, Sound};
use slint::{ComponentHandle, Image, Model, ModelRc, Timer, TimerMode, VecModel};
use slint::winit_030::WinitWindowAccessor;
use catalog::{Focus, ITEMS};
use search::{Found, Hit};
use stage::{Stage, Under};

slint::include_modules!();

/// O gabinete anda a 30 quadros por segundo e as amostras dos efeitos, à metade. Com a câmera em movimento, ele vai a 60.
const TICK: Duration = Duration::from_millis(33);
const HALF: Duration = Duration::from_millis(16);
/// Na aba Presets os cartões e os exemplos se revezam: cada um anda 10 vezes por segundo.
const TURNS: Duration = Duration::from_millis(50);
/// Com a tela parada, ou sem ninguém a vendo, a janela só confere de vez em quando se algo mudou.
const REST: Duration = Duration::from_millis(200);
/// Depois deste tempo sem o computador em 3D à vista, a memória dele é devolvida.
const ASLEEP: Duration = Duration::from_secs(60);
/// De quanto em quanto ela olha o que o motor achou e, a cada tantas olhadas, se há outro programa de luz aberto.
const LOOK: Duration = Duration::from_secs(1);
const RIVALS: u32 = 5;
/// Arrastando um controle, a configuração vai para o disco no máximo neste ritmo.
const SAVE: Duration = Duration::from_millis(60);
/// A altura de uma linha de amostras na lista de efeitos.
const ROW: f32 = 84.0;
const PORTS: [Port; 3] = [Port::First, Port::Second, Port::Both];
/// As páginas, na numeração da tela.
const LIGHTS: i32 = 0;
const BUILD: i32 = 1;
const SETTINGS: i32 = 2;
const PRESETS: i32 = 3;
/// Os tempos do carrossel, em segundos, na ordem dos botões.
const EVERY: [u32; 5] = [30, 60, 300, 900, 3600];
/// Nos exemplos dos dois modos do carrossel: quantos segundos fica cada preset, e o tamanho do gabinete em pontos.
const PACE: f64 = 2.6;
const EXAMPLE: (f32, f32) = (190.0, 104.0);
const EXAMPLES: usize = 2;
/// Quanto tempo um aviso fica no pé da janela.
const NOTICE: Duration = Duration::from_secs(5);
/// Mexeu na janela e parou por este tempo: o lugar dela fica guardado.
const SETTLED: Duration = Duration::from_millis(400);

const PALETTES: [(&str, &[Rgb]); 8] = [
    ("Kage", &[Rgb(255, 80, 16), Rgb(255, 170, 60), Rgb(255, 235, 210)]),
    ("Pôr do sol", &[Rgb(255, 70, 90), Rgb(255, 140, 50), Rgb(130, 60, 200)]),
    ("Oceano", &[Rgb(0, 60, 200), Rgb(0, 160, 220), Rgb(120, 240, 220)]),
    ("Floresta", &[Rgb(20, 120, 50), Rgb(110, 200, 60), Rgb(230, 220, 120)]),
    ("Brasa", &[Rgb(200, 20, 0), Rgb(255, 110, 0), Rgb(255, 220, 120)]),
    ("Gelo", &[Rgb(60, 130, 255), Rgb(160, 215, 255), Rgb(255, 255, 255)]),
    ("Ameixa", &[Rgb(120, 30, 160), Rgb(220, 60, 150), Rgb(255, 150, 170)]),
    ("RGB", &[Rgb(255, 0, 0), Rgb(0, 255, 0), Rgb(0, 0, 255)]),
];

/// As cores prontas, na ordem em que aparecem depois das favoritas.
const READY: [Rgb; FAVORITES] = [
    Rgb(255, 0, 0),
    Rgb(255, 80, 16),
    Rgb(255, 150, 0),
    Rgb(255, 220, 0),
    Rgb(150, 255, 0),
    Rgb(0, 255, 60),
    Rgb(0, 255, 170),
    Rgb(0, 230, 255),
    Rgb(0, 130, 255),
    Rgb(0, 0, 255),
    Rgb(110, 0, 255),
    Rgb(200, 0, 255),
    Rgb(255, 0, 150),
    Rgb(255, 170, 110),
    Rgb(255, 255, 255),
];

#[derive(Default)]
struct Senses {
    live: Live,
    sound: Sound,
    processor: Processor,
    graphics: Graphics,
}

impl Senses {
    fn update(&mut self, hears: bool, uses: impl Fn(Effect) -> bool, step: f32) {
        if hears || uses(Effect::SoundLevel) || uses(Effect::SoundPulse) || uses(Effect::SoundWave) {
            // O motor guarda 60 volumes por segundo, e aqui passam 30: cada um vale por dois.
            let level = self.sound.level(step);
            self.live.sound.copy_within(..Live::PAST - 2, 2);
            self.live.sound[..2].fill(level);
        }
        if uses(Effect::Processor) {
            self.live.processor = self.processor.load(step);
        }
        if uses(Effect::Graphics) {
            self.live.graphics = self.graphics.heat(step);
        }
        if uses(Effect::GraphicsLoad) {
            self.live.graphics_load = self.graphics.load(step);
        }
    }
}

/// Um efeito da lista: um dos prontos ou um montado pela pessoa.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Choice {
    Ready(Effect),
    Own(u32),
}

struct App {
    config: Config,
    /// Data do arquivo na última leitura ou gravação daqui: se mudar, foi o menu da bandeja.
    known: Option<SystemTime>,
    /// As peças que os controles mudam, na ordem do gabinete. Nunca vazia.
    chosen: Vec<u32>,
    family: Family,
    /// A lista mostra os efeitos que a pessoa montou.
    mine: bool,
    /// O editor está aberto, nesta camada do efeito em uso.
    editing: bool,
    layer: usize,
    hits: Vec<Hit>,
    color: usize,
    /// A cor com que se pinta LED por LED.
    brush: Rgb,
    /// A pergunta da ordem das cores: 0 nenhuma, 1 a primeira cor, 2 a segunda; e o que se viu na primeira.
    asking: (i32, usize),
    /// O tom do seletor, que não se perde quando a cor vira cinza ou preto.
    hue: f32,
    dirty: bool,
    /// Mudou só o que é da janela: grava sem incomodar o motor.
    moved: bool,
    page: i32,
    ticks: u32,
    /// A última olhada no motor e quantas já foram; e a última vez que se conferiu se alguém vê a janela.
    looked: Instant,
    looks: u32,
    peeked: Instant,
    unseen: bool,
    /// A última vez em que o computador em 3D estava à vista.
    watched: Instant,
    stage: Stage,
    /// Quanto das luzes já acendeu na tela da atualização, de 0 a 1.
    lit: f32,
    /// O tamanho do gabinete na tela, em pontos.
    area: (f32, f32),
    /// O nome da peça que se olha de perto, se tiver um próprio, e o que há para dizer dela além da ficha.
    caption: (String, String),
    /// O preset da vez no carrossel, e o que estava antes dele enquanto um passa para o outro.
    riding: Option<usize>,
    before: Option<(Vec<Group>, f64)>,
    presets: Rc<VecModel<PresetItem>>,
    /// Os presets dos exemplos do carrossel, desde quando eles estão tocando e a última vez mostrada.
    samples: Vec<Preset>,
    playing: (f64, Option<u64>),
    film: Rc<VecModel<FilmItem>>,
    sets: Rc<VecModel<SetItem>>,
    glows: Rc<VecModel<Image>>,
    /// As luzes do último quadro, e quanto de cada peça aparece: quem não foi escolhido fica quase apagado.
    shown: Vec<(u32, Vec<Color>)>,
    faded: Vec<(u32, f32)>,
    painted: Instant,
    senses: Senses,
    state: State,
    effects: Rc<VecModel<EffectItem>>,
    /// Quando voltar a mostrar as cores de montagem: depois de piscar uma peça, e de tempos em tempos, para o motor saber que
    /// a janela continua ali.
    remind: Instant,
}

impl App {
    fn all(&self) -> Vec<u32> {
        self.config.parts.iter().map(|p| p.id).collect()
    }

    fn everything(&self) -> bool {
        self.chosen.len() == self.config.parts.len()
    }

    fn choose(&mut self, ids: &[u32]) {
        let ids = self.config.bound(ids);
        self.chosen = if ids.is_empty() { self.all() } else { ids };
        self.layer = 0;
        self.color = 0;
        self.look_at_color();
        self.drop_question();
        self.family = self.effect().family();
        self.mine = self.own().is_some();
        self.editing &= self.mine;
    }

    /// Soma às escolhidas, ou tira, se todas já estavam.
    fn toggle(&mut self, ids: &[u32]) {
        let ids = self.config.bound(ids);
        let inside = ids.iter().all(|id| self.chosen.contains(id));
        // Partindo de tudo, a primeira peça começa uma escolha nova.
        let mut next: Vec<u32> = if self.everything() { Vec::new() } else { self.chosen.clone() };
        if inside && !next.is_empty() {
            next.retain(|id| !ids.contains(id));
        } else {
            next.extend(ids);
        }
        self.choose(&next);
    }

    fn group(&self) -> Group {
        self.chosen.iter().find_map(|id| self.config.group_of(*id)).cloned().unwrap_or_default()
    }

    /// O efeito montado que estas peças estão tocando.
    fn own(&self) -> Option<&Own> {
        self.config.own(self.group().scene.own?)
    }

    fn own_layer(&self) -> Option<&Layer> {
        let own = self.own()?;
        own.layers.get(self.layer.min(own.layers.len() - 1))
    }

    fn tune(&self) -> Tune {
        self.own_layer().map_or_else(|| self.group().scene.tune(), |l| l.tune.clone())
    }

    fn effect(&self) -> Effect {
        self.group().scene.effect
    }

    /// O efeito em uso é o de pintar LED por LED.
    fn painting(&self) -> bool {
        self.own().is_none() && self.effect() == Effect::Paint
    }

    /// As cores da pintura, uma por LED, e quantas mostrar em cada linha: um pente por linha, quando são todos iguais.
    fn canvas(&self) -> (Vec<Rgb>, usize) {
        let group = self.group();
        let (total, each) = self.config.lamps(&group);
        let colors: Vec<Rgb> = group.scene.tune_of(Effect::Paint).colors.into_iter().cycle().take(total).collect();
        let columns = each.filter(|n| *n <= 24 && total / n <= 4).unwrap_or_else(|| total.div_ceil(total.div_ceil(20)));
        (colors, columns.max(1))
    }

    fn repaint(&mut self, change: impl FnOnce(&mut Vec<Rgb>)) {
        // Primeiro as escolhidas viram um grupo só: é ele que diz quantos LEDs o desenho tem.
        self.change(|_| ());
        let (mut colors, _) = self.canvas();
        change(&mut colors);
        self.change(|g| g.scene.set_tune(Tune { colors, ..g.scene.tune() }));
    }

    /// As favoritas e, no lugar que sobra, as prontas.
    fn shades(&self) -> Vec<Rgb> {
        let ready = READY.into_iter().filter(|c| !self.config.favorites.contains(c));
        self.config.favorites.iter().copied().chain(ready).take(FAVORITES).collect()
    }

    /// Acende só um dos bytes de cor na peça escolhida, para a pessoa dizer que cor viu.
    fn ask_order(&mut self, step: i32, first: usize) {
        if let Some(id) = self.chosen.first() {
            self.asking = (step, first);
            system::tell_both(MSG_ORDER, *id as usize, step as isize - 1);
        }
    }

    fn drop_question(&mut self) {
        if std::mem::take(&mut self.asking).0 != 0 {
            system::tell(MSG_ORDER, 0);
        }
    }

    fn answer(&mut self, seen: usize) {
        match self.asking {
            (1, _) => self.ask_order(2, seen),
            (2, first) => {
                let (id, order) = (self.chosen.first().copied(), Order::seen(first, seen));
                if let (Some(id), Some(_)) = (id, order) {
                    self.config.set_order(id, order);
                }
                self.drop_question();
            }
            _ => {}
        }
    }

    /// Diz que há ou não uma fita numa saída de 12 V.
    fn use_outlet(&mut self, outlet: u8, on: bool) {
        self.drop_question();
        self.config.plug_plain(outlet, on);
        // A ficha não fica com uma peça que saiu.
        if self.piece().is_none() {
            self.chosen = self.config.parts.first().map(|p| p.id).into_iter().collect();
        }
    }

    /// Quem mexe nas luzes assume o comando: o carrossel para no preset que estava mostrando.
    fn stop_ride(&mut self) {
        self.config.carousel.on = false;
        self.riding = None;
        self.before = None;
    }

    /// Acompanha o carrossel. `true` quando trocou de preset.
    fn ride(&mut self) -> bool {
        self.before.take_if(|(_, since)| now() - *since > FADE);
        let at = self.config.riding(now()).map(|(at, _)| at);
        if at == self.riding {
            return false;
        }
        if let Some(at) = at {
            if self.riding.is_some() {
                self.before = Some((self.config.groups.clone(), now()));
            }
            self.config.wear(at);
        }
        self.riding = at;
        true
    }

    fn wear(&mut self, preset: usize) {
        self.stop_ride();
        self.config.on = true;
        self.config.wear(preset);
        self.choose(&[]);
    }

    /// Mexer nas escolhidas junta todas elas na mesma cena.
    fn change(&mut self, change: impl FnOnce(&mut Group)) {
        self.stop_ride();
        let chosen = self.chosen.clone();
        if let Some(group) = self.config.join(&chosen) {
            change(group);
        }
    }

    /// Mexe na camada aberta do efeito montado; ele muda em todo lugar em que está sendo usado.
    fn edit_layer(&mut self, change: impl FnOnce(&mut Layer)) {
        self.edit_own(|own, at| {
            if let Some(layer) = own.layers.get_mut(at) {
                change(layer);
            }
        });
    }

    fn edit_own(&mut self, change: impl FnOnce(&mut Own, usize)) {
        self.stop_ride();
        let (id, layer) = (self.group().scene.own, self.layer);
        if let Some(own) = self.config.own.iter_mut().find(|o| Some(o.id) == id) {
            change(own, layer.min(own.layers.len() - 1));
            own.fit();
        }
    }

    /// Põe um efeito nas peças escolhidas: pronto ou montado.
    fn play(&mut self, choice: Choice) {
        self.change(|g| {
            g.off = false;
            match choice {
                Choice::Ready(effect) => (g.scene.effect, g.scene.own) = (effect, None),
                Choice::Own(id) => g.scene.own = Some(id),
            }
        });
        self.layer = 0;
        self.pick(0);
    }

    fn go(&mut self, page: i32) {
        if self.page == page {
            return;
        }
        if self.page == BUILD {
            system::tell(MSG_FIND, 0);
        }
        self.drop_question();
        self.page = page;
        self.playing = (now(), None);
        self.step_back();
        self.stage.rest();
        if page == BUILD {
            show_badges(self);
            self.chosen.truncate(1);
        } else {
            self.choose(&[]);
        }
    }

    fn open_found(&mut self, at: usize) {
        let Some(what) = self.hits.get(at).map(|h| h.what) else { return };
        self.hits.clear();
        match what {
            Found::Effect(effect) => {
                self.go(LIGHTS);
                self.play(Choice::Ready(effect));
                (self.family, self.mine, self.editing) = (effect.family(), false, false);
            }
            Found::Own(id) => {
                self.go(LIGHTS);
                self.play(Choice::Own(id));
                self.mine = true;
            }
            Found::Preset(preset) => {
                self.go(LIGHTS);
                self.wear(preset);
            }
            Found::Part(id) => {
                self.go(LIGHTS);
                self.choose(&[id]);
                self.look(id);
            }
            Found::Item(item) => {
                self.go(LIGHTS);
                self.visit(Focus::item(item));
            }
            Found::Page(page) => self.go(page),
            Found::Setting(_) => self.go(SETTINGS),
            // Quem abre é a janela.
            Found::Ask(_) => {}
        }
    }

    fn edit(&mut self, change: impl FnOnce(&mut Tune)) {
        if self.own().is_some() {
            return self.edit_layer(|l| change(&mut l.tune));
        }
        self.change(|g| {
            let mut tune = g.scene.tune();
            change(&mut tune);
            g.scene.set_tune(tune);
        });
    }

    fn picked(&self) -> Rgb {
        if self.painting() {
            return self.brush;
        }
        self.tune().colors.get(self.color).copied().unwrap_or(Rgb(255, 255, 255))
    }

    fn look_at_color(&mut self) {
        let (hue, saturation, _) = self.picked().hsv();
        if saturation > 0.0 {
            self.hue = hue;
        }
    }

    fn pick(&mut self, at: usize) {
        self.color = at;
        self.look_at_color();
    }

    fn paint(&mut self, color: Color) {
        if self.painting() {
            self.brush = Rgb::from_color(color);
            return;
        }
        let at = self.color;
        self.edit(|t| {
            if let Some(c) = t.colors.get_mut(at) {
                *c = Rgb::from_color(color);
            }
        });
    }

    fn listed(&self) -> Vec<Choice> {
        if self.mine {
            return self.config.own.iter().map(|o| Choice::Own(o.id)).collect();
        }
        Effect::ALL.into_iter().filter(|e| e.family() == self.family).map(Choice::Ready).collect()
    }

    fn name_of(&self, choice: Choice) -> String {
        match choice {
            Choice::Ready(effect) => effect.traits().name.into(),
            Choice::Own(id) => self.config.own(id).map(|o| o.name.clone()).unwrap_or_default(),
        }
    }

    /// Os atalhos de escolha acima do gabinete.
    fn sets(&self) -> Vec<(&'static str, Vec<u32>)> {
        let of = |test: &dyn Fn(&Part) -> bool| -> Vec<u32> {
            let ids: Vec<u32> = self.config.parts.iter().filter(|p| test(p)).map(|p| p.id).collect();
            self.config.bound(&ids)
        };
        let mirrored = self.config.mirrored;
        let wanted: [(&str, Vec<u32>); 7] = [
            ("Tudo", self.all()),
            // As do radiador podem estar noutro conector, com luz própria.
            (if mirrored { "Gabinete" } else { "Ventoinhas" }, of(&|p| p.kind == Kind::Fan && !(mirrored && p.cooler()))),
            ("Watercooler", of(&Part::cooler)),
            ("Faixa", of(&|p| p.kind == Kind::Strip)),
            ("Memória", of(&|p| p.kind == Kind::Memory)),
            ("Placa de vídeo", of(&|p| p.kind == Kind::Graphics)),
            ("12 V", of(&|p| p.kind == Kind::Plain)),
        ];
        let mut sets: Vec<(&str, Vec<u32>)> = Vec::new();
        for (name, ids) in wanted {
            // Num controlador que repete, vários atalhos dariam na mesma coisa.
            if !ids.is_empty() && !sets.iter().any(|(_, other)| *other == ids) {
                sets.push((name, ids));
            }
        }
        sets
    }

    fn piece(&self) -> Option<&Part> {
        self.config.part(*self.chosen.first()?)
    }

    fn alter(&mut self, change: impl FnOnce(&mut Part)) {
        let id = self.chosen.first().copied();
        if let Some(part) = self.config.parts.iter_mut().find(|p| Some(p.id) == id) {
            change(part);
        }
        self.config.line_up();
    }

    /// As cores de cada peça agora: as do efeito, ou as que identificam cada uma na montagem.
    /// As luzes de agora na ordem do gabinete, com só o começo da fila aceso: `lit` vai de 0 a 1. Com tudo apagado pela pessoa,
    /// valem as cores do Kage.
    fn lights_up_to(&self, lit: f32) -> Vec<(u32, Vec<Color>)> {
        let mut leds = Vec::with_capacity(self.config.parts.len());
        self.config.play(now(), &self.senses.live, |p, l| leds.push((p.id, l.to_vec())));
        if leds.iter().flat_map(|(_, l)| l).all(|c| c.iter().sum::<f32>() < 0.05) {
            leds.iter_mut().flat_map(|(_, l)| l).for_each(|c| *c = Rgb(255, 80, 16).color());
        }
        let total: usize = leds.iter().map(|(_, l)| l.len()).sum();
        // Um LED e meio de transição: a frente anda macia, sem pular de um para o outro.
        let front = lit * (total as f32 + 1.5);
        for (i, color) in leds.iter_mut().flat_map(|(_, l)| l).enumerate() {
            *color = scale(*color, ((front - i as f32) / 1.5).clamp(0.0, 1.0));
        }
        leds
    }

    fn lights(&self) -> Vec<(u32, Vec<Color>)> {
        let mut leds = Vec::with_capacity(self.config.parts.len());
        if self.page == BUILD {
            // Quem está nos dois conectores aparece meio de cada cor.
            let shown = |p: &Part| (0..2).filter(|s| p.port.covers(*s)).flat_map(|s| [scale(self.config.mark(p, s).color(), 0.9); 6]).collect();
            leds.extend(self.config.parts.iter().map(|p| (p.id, shown(p))));
        } else if self.config.on {
            // Na tela o brilho baixo não some: dá para ver o que está escolhido. À noite ela não escurece.
            let level = 0.3 + 0.7 * f32::from(self.config.brightness.min(100)) / 100.0;
            let each = |p: &Part, l: &[Color]| leds.push((p.id, l.iter().map(|c| scale(*c, level)).collect()));
            match &self.before {
                Some((old, since)) => {
                    let k = ((now() - since) / FADE).clamp(0.0, 1.0) as f32;
                    self.config.play_from(old, k * k * (3.0 - 2.0 * k), now(), &self.senses.live, each);
                }
                None => self.config.play(now(), &self.senses.live, each),
            }
        }
        leds
    }
}

impl App {
    /// Chega perto de uma peça e diz o que ela é.
    fn look(&mut self, id: u32) {
        let Some(part) = self.config.part(id).cloned() else { return };
        let Some(piece) = stage::piece_of(&self.config, &part) else { return };
        self.stage.enter(piece);
        let others = self.config.bound(&[id]).len() - 1;
        let note = if others > 0 && self.config.mirrored { format!("Acende igual a outras {others} peças: o controlador repete o sinal.") } else { String::new() };
        self.caption = (part.name, note);
    }

    /// Mostra um componente sozinho. Se ele acende, os ajustes embaixo passam a ser os dele.
    fn visit(&mut self, focus: Focus) {
        self.stage.go(focus);
        self.caption = Default::default();
        let lit: Vec<u32> = self.config.parts.iter().filter(|p| stage::piece_of(&self.config, p).is_some_and(|n| focus.shows(n))).map(|p| p.id).collect();
        if !lit.is_empty() && self.page != BUILD {
            self.choose(&lit);
        }
    }

    fn turn(&mut self, by: i32) {
        self.stage.turn(by);
        if let Some(focus) = self.stage.focus() {
            self.visit(focus);
        }
    }

    /// Volta um passo: do que mora na placa-mãe para ela; do resto, para o gabinete.
    fn go_back(&mut self) {
        match self.stage.home() {
            Some(home) => self.visit(home),
            None => self.step_back(),
        }
    }

    fn step_back(&mut self) {
        self.stage.leave();
        self.caption = Default::default();
    }

    fn click(&mut self, wide: bool) {
        match self.stage.under(&self.config) {
            Some(Under::Part(id)) => {
                // Na montagem se mexe numa peça de cada vez, mesmo que ela repita outra.
                if self.page == BUILD {
                    self.drop_question();
                    self.chosen = vec![id];
                } else if wide {
                    return self.toggle(&[id]);
                } else {
                    self.choose(&[id]);
                }
                self.look(id);
            }
            Some(Under::Item(item)) => self.visit(Focus::item(item)),
            None => {
                if self.stage.focused() {
                    self.go_back();
                }
                if self.page != BUILD {
                    self.choose(&[]);
                }
            }
        }
    }

    /// Os atalhos levam junto a câmera quando há um lugar só para olhar.
    fn click_set(&mut self, at: usize, wide: bool) {
        let Some((name, ids)) = self.sets().into_iter().nth(at) else { return };
        if wide && at > 0 {
            if self.stage.focused() {
                self.step_back();
            }
            return self.toggle(&ids);
        }
        self.choose(&ids);
        self.caption = Default::default();
        match piece_for(name) {
            Some(piece) => self.stage.enter(piece),
            None if at > 0 && self.on_stage() => self.stage.open_up(),
            None => self.step_back(),
        }
    }

    /// Alguma das escolhidas aparece no computador em 3D. A fita de uma saída de 12 V pode estar em qualquer lugar.
    fn on_stage(&self) -> bool {
        self.chosen.iter().filter_map(|id| self.config.part(*id)).any(|p| stage::piece_of(&self.config, p).is_some())
    }

    /// As luzes na tela, com as peças que não foram escolhidas quase apagadas.
    fn spotlight(&mut self) -> Vec<(u32, Vec<Color>)> {
        let time = std::mem::replace(&mut self.painted, Instant::now()).elapsed().as_secs_f32().min(0.1);
        let some = self.page == LIGHTS && !self.everything() && !self.stage.focused() && self.on_stage();
        let mut leds = self.lights();
        self.shown.clone_from(&leds);
        self.faded.retain(|(id, _)| leds.iter().any(|(l, _)| l == id));
        for (id, line) in &mut leds {
            let at = self.faded.iter().position(|(f, _)| f == id).unwrap_or_else(|| {
                self.faded.push((*id, 1.0));
                self.faded.len() - 1
            });
            let wanted = if some && !self.chosen.contains(id) { 0.07 } else { 1.0 };
            let seen = &mut self.faded[at].1;
            *seen += (wanted - *seen) * (1.0 - (-time * 9.0).exp());
            line.iter_mut().for_each(|c| *c = scale(*c, *seen));
        }
        leds
    }
}

/// O desenho do botão de cada grupo de peças.
fn kind_of(set: &str) -> i32 {
    match set {
        "Gabinete" | "Ventoinhas" => 1,
        "Watercooler" => 2,
        "Faixa" | "12 V" => 3,
        "Memória" => 4,
        "Placa de vídeo" => 5,
        _ => 0,
    }
}

/// A peça do modelo que se vê sozinha quando o grupo é escolhido. As espalhadas pelo gabinete não têm uma.
fn piece_for(set: &str) -> Option<&'static str> {
    match set {
        "Watercooler" => Some("bomba"),
        "Memória" => Some("memoria-1"),
        "Placa de vídeo" => Some("placa de video"),
        _ => None,
    }
}

/// O que dizer da memória: se está boa, a frase e o botão que resolve.
fn memory_note(state: &State) -> (bool, String, &'static str) {
    let old = state.helper < VERSION;
    let (text, action) = match state.sticks.len() {
        _ if !state.memory => ("O Windows pede a sua permissão uma vez.".into(), "Ativar"),
        0 => match state.trouble {
            Trouble::NoDriver => ("Falta o driver MsIo, que vem com o RGB Fusion.".into(), "Tentar de novo"),
            Trouble::Blocked => ("O Windows não deixou abrir o driver da memória.".into(), "Tentar de novo"),
            Trouble::Busy => ("Outro programa está usando a memória. A busca se repete sozinha.".into(), ""),
            Trouble::NoLight => ("Nenhum pente com um chip de luz conhecido.".into(), ""),
            Trouble::Unknown => ("Nenhum pente com luz encontrado.".into(), if old { "Atualizar" } else { "" }),
        },
        n => (format!("{n} {}", if n == 1 { "pente com luz" } else { "pentes com luz" }), if old { "Atualizar" } else { "" }),
    };
    (state.memory && !state.sticks.is_empty(), text, action)
}

/// "1 preset", "3 presets"
fn counted(n: usize) -> String {
    format!("{n} {}", if n == 1 { "preset" } else { "presets" })
}

/// O que o carrossel está fazendo, em uma linha.
fn ride_note(config: &Config) -> String {
    match config.riding(now()) {
        Some((at, _)) => {
            let left = config.next_turn(now()).unwrap_or(0.0).ceil() as u64;
            let time = if left >= 60 { format!("{} min", left.div_ceil(60)) } else { format!("{left} s") };
            format!("{} · troca em {time}", config.presets[at].name)
        }
        None if !config.presets.iter().any(|p| p.rides) => "Marque nos cartões quem entra na roda.".into(),
        None => "Troca de preset sozinho, com uma passagem suave.".into(),
    }
}

fn swatch(c: Rgb) -> slint::Color {
    slint::Color::from_rgb_u8(c.0, c.1, c.2)
}

fn shown(c: Color) -> slint::Color {
    let Rgb(r, g, b) = Rgb::from_color(c);
    slint::Color::from_rgb_u8(r, g, b)
}

fn place_of<T: PartialEq>(all: &[(T, &str)], it: T) -> i32 {
    all.iter().position(|(v, _)| *v == it).unwrap_or(0) as i32
}

fn names_of<T>(all: &[(T, &'static str)]) -> ModelRc<slint::SharedString> {
    list(all.iter().map(|(_, n)| (*n).into()).collect())
}

fn modified() -> Option<SystemTime> {
    std::fs::metadata(Config::path()).ok()?.modified().ok()
}

fn list<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

/// Leva a configuração para a tela.
fn refresh(ui: &AppWindow, app: &mut App) {
    let (group, tune) = (app.group(), app.tune());
    let effect = group.scene.effect;
    let mut traits = effect.traits();
    let own = app.own().cloned();
    if own.is_some() {
        traits = Traits { name: "", colors: (1, 6), animated: true, direction: true, size: Some("Tamanho") };
    }
    let (min, max) = traits.colors;
    ui.set_on(app.config.on);
    ui.set_brightness(f32::from(app.config.brightness));
    ui.set_page(app.page);

    let sets = app.sets();
    let everything = app.everything();
    let name = sets.iter().find(|(_, ids)| *ids == app.chosen).map(|(name, _)| (*name).to_string());
    let alone = (app.chosen.len() == 1).then(|| app.piece().map(|p| p.name.clone())).flatten();
    ui.set_chosen(alone.or(name).unwrap_or_else(|| format!("{} peças", app.chosen.len())).into());
    // Os mesmos botões continuam no lugar: refeitos no meio de um clique, eles o perderiam.
    let item = |(name, ids): &(&str, Vec<u32>)| SetItem { name: (*name).into(), active: *ids == app.chosen, kind: kind_of(name) };
    if app.sets.iter().map(|s| s.name).eq(sets.iter().map(|(name, _)| *name)) {
        sets.iter().enumerate().for_each(|(i, set)| app.sets.set_row_data(i, item(set)));
    } else {
        app.sets.set_vec(sets.iter().map(item).collect::<Vec<_>>());
        app.glows.set_vec(vec![Image::default(); sets.len()]);
    }
    ui.set_everything(everything);
    ui.set_mixed(app.config.split(&app.chosen) > 1);
    ui.set_synced(app.config.groups.len() < 2);
    let item = app.stage.focus().map(|f| (f, &ITEMS[f.item]));
    let kind = item.map_or("", |(f, i)| if f.fan.is_some() && !app.caption.0.is_empty() { &app.caption.0 } else { i.kind });
    ui.set_look_kind(kind.into());
    ui.set_look_title(item.map_or("", |(_, i)| i.name).into());
    ui.set_look_note(app.caption.1.as_str().into());
    ui.set_look_place(item.map_or(String::new(), |(f, _)| format!("{} de {}", f.item + 1, ITEMS.len())).into());
    ui.set_look_specs(list(item.map_or(Vec::new(), |(_, i)| i.specs.iter().map(|(label, value)| SpecItem { label: (*label).into(), value: (*value).into() }).collect())));

    ui.set_family(if app.mine { 4 } else { app.family as i32 });
    ui.set_effect_name(own.as_ref().map_or(traits.name, |o| o.name.as_str()).into());
    ui.set_level(f32::from(group.level));
    ui.set_lit(!group.off);
    ui.set_mine(own.is_some());
    ui.set_editing(app.editing && own.is_some());
    if let Some(own) = &own {
        let at = app.layer.min(own.layers.len() - 1);
        let layer = &own.layers[at];
        let strip = |l: &Layer| preview::strip(&l.tune.colors.iter().map(|c| c.color()).collect::<Vec<_>>());
        let title = |l: &Layer| format!("{} · {}", l.shape.name(), l.motion.name());
        // De cima para baixo na tela, como elas se cobrem.
        ui.set_layers(list(own.layers.iter().map(|l| LayerItem { title: title(l).into(), strip: strip(l) }).collect()));
        ui.set_layer(at as i32);
        ui.set_layer_can_add(own.layers.len() < LAYERS);
        ui.set_layer_shape(place_of(Shape::ALL, layer.shape));
        ui.set_layer_motion(place_of(Motion::ALL, layer.motion));
        ui.set_layer_beat(place_of(Beat::ALL, layer.beat));
        ui.set_layer_blend(place_of(Blend::ALL, layer.blend));
        ui.set_count(f32::from(layer.count));
        ui.set_hearing(f32::from(layer.hearing));
    }
    let painting = app.painting();
    let (canvas, columns) = if painting { app.canvas() } else { (Vec::new(), 1) };
    ui.set_canvas(list(canvas.into_iter().map(swatch).collect()));
    ui.set_canvas_columns(columns as i32);
    ui.set_brush(swatch(app.brush));
    ui.set_shades(list(app.shades().into_iter().map(swatch).collect()));
    ui.set_favored(app.config.favorites.contains(&app.picked()));
    ui.set_colors(list(if painting { Vec::new() } else { tune.colors.iter().map(|c| shown(c.color())).collect() }));
    ui.set_color_index(app.color as i32);
    ui.set_has_colors(max > 0);
    ui.set_has_palettes(max >= 2);
    ui.set_can_add(tune.colors.len() < max && !painting);
    ui.set_can_remove(tune.colors.len() > min && !painting);
    ui.set_animated(traits.animated && (own.is_some() || !matches!(effect, Effect::SoundLevel)));
    ui.set_has_direction(traits.direction);
    ui.set_direction(i32::from(tune.reverse));
    ui.set_has_travel((own.is_some() || !effect.even()) && app.config.bound(&app.chosen[..1]).len() < app.chosen.len());
    ui.set_travel(i32::from(group.across));
    ui.set_size_label(traits.size.unwrap_or_default().into());
    ui.set_speed(f32::from(tune.speed));
    ui.set_size(f32::from(tune.size));
    let picked = app.picked();
    let (_, saturation, value) = picked.hsv();
    ui.set_hue(app.hue);
    ui.set_hue_color(shown(hsv(app.hue, 1.0, 1.0)));
    ui.set_saturation(saturation);
    ui.set_value(value);
    ui.set_hex(String::from(picked).into());

    ui.set_mirrored(i32::from(app.config.mirrored));
    if let Some(part) = app.piece() {
        let wired: Vec<u32> = app.config.parts.iter().filter(|p| p.wired()).map(|p| p.id).collect();
        ui.set_piece_kind(part.kind as i32);
        ui.set_piece_name(part.name.as_str().into());
        ui.set_piece_port(PORTS.iter().position(|p| *p == part.port).unwrap_or(2) as i32);
        ui.set_piece_leds(f32::from(part.leds));
        ui.set_piece_first(wired.first() == Some(&part.id));
        ui.set_piece_last(wired.last() == Some(&part.id));
        let order = part.outlets().first().and_then(|o| app.config.orders.get(o)).copied();
        ui.set_piece_order(order.map(String::from).unwrap_or_default().into());
        ui.set_outlet_chosen(if part.kind == Kind::Plain { part.name.as_str() } else { "" }.into());
    }
    let used = |outlet: u8| app.config.parts.iter().any(|p| p.kind == Kind::Plain && p.first == u16::from(outlet));
    ui.set_outlet_c1(used(PLAIN[0].0));
    ui.set_outlet_c2(used(PLAIN[1].0));
    ui.set_outlet_cpu(used(PLAIN[2].0));
    ui.set_order_step(app.asking.0);
    ui.set_order_first(app.asking.1 as i32);
    let rows = &app.presets;
    while rows.row_count() > app.config.presets.len() {
        rows.remove(rows.row_count() - 1);
    }
    for (i, p) in app.config.presets.iter().enumerate() {
        let item = PresetItem {
            name: p.name.as_str().into(),
            picture: rows.row_data(i).unwrap_or_default().picture,
            active: app.config.on && p.groups == app.config.groups,
            rides: p.rides,
        };
        if i < rows.row_count() { rows.set_row_data(i, item) } else { rows.push(item) }
    }
    ui.set_carousel(app.config.carousel.on);
    ui.set_carousel_every(EVERY.iter().position(|e| *e >= app.config.carousel.every).unwrap_or(EVERY.len() - 1) as i32);
    ui.set_carousel_order(i32::from(app.config.carousel.shuffle));
    ui.set_carousel_note(ride_note(&app.config).into());
    let samples = app.config.samples();
    if samples != app.samples {
        app.film.set_vec(samples.iter().map(|p| FilmItem { name: p.name.as_str().into(), ..FilmItem::default() }).collect::<Vec<_>>());
        (app.samples, app.playing) = (samples, (now(), None));
    }

    ui.set_folded(app.config.folded);
    app.stage.folded = app.config.folded;
    ui.set_boost(f32::from(app.config.boost));
    let night = app.config.night;
    ui.set_night(night.on);
    ui.set_night_from(i32::from(night.from));
    ui.set_night_to(i32::from(night.to));
    ui.set_night_level(f32::from(night.level));
    let found = |h: &Hit| FoundItem {
        kind: match h.what {
            Found::Effect(_) => 0,
            Found::Own(_) => 1,
            Found::Preset(_) => 2,
            Found::Part(_) => 3,
            Found::Item(_) => 5,
            Found::Page(_) | Found::Setting(_) | Found::Ask(_) => 4,
        },
        name: h.name.as_str().into(),
        place: h.place.as_str().into(),
    };
    ui.set_found(list(app.hits.iter().map(found).collect()));

    ui.set_tray(app.config.tray);
    ui.set_rest_with_screen(app.config.rest_with_screen);
    ui.set_on_exit(i32::from(app.config.dark_on_exit));
    ui.set_on_shutdown(i32::from(app.config.ends_dark(true)));
    ui.set_opening(i32::from(app.config.centered));
    ui.set_look(app.config.theme as i32);
    follow_theme(ui, app);

    let names: Vec<String> = app.listed().into_iter().map(|c| app.name_of(c)).collect();
    let same = app.effects.row_count() == names.len() && names.iter().enumerate().all(|(i, n)| app.effects.row_data(i).is_some_and(|e| e.name == n.as_str() && e.own == app.mine));
    if !same {
        app.effects.set_vec(names.iter().map(|n| EffectItem { name: n.as_str().into(), own: app.mine, ..EffectItem::default() }).collect::<Vec<_>>());
        app.ticks = 0;
    }
}

/// A cor que a escolha pede agora. Seguindo o Windows, ele pode mudar com a janela aberta.
fn follow_theme(ui: &AppWindow, app: &App) {
    let windows = system::windows_dark();
    ui.set_windows_dark(windows);
    ui.global::<Theme>().set_dark(match app.config.theme {
        ThemeChoice::System => windows,
        ThemeChoice::Light => false,
        ThemeChoice::Dark => true,
    });
}

/// Quem está à vista: o que o motor achou e se há outro programa de luz aberto.
fn look_around(ui: &AppWindow, app: &mut App) {
    let mut state = State::load();
    follow_theme(ui, app);
    ui.set_outdated(state.memory && state.helper < WITH_FANS);
    // O giro muda o tempo todo, e só interessa a esta linha da tela.
    let fan = state.fan.take();
    ui.set_fan_known(fan.is_some());
    ui.set_fan_rpm(fan.map_or(0, |f| i32::from(f.rpm)));
    ui.set_fan_heat(fan.map_or(0, |f| i32::from(f.heat)));
    ui.set_connected(state.connected);
    ui.set_chip(state.chip.as_str().into());
    ui.set_memory(state.memory);
    let (good, note, action) = memory_note(&state);
    ui.set_memory_good(good);
    ui.set_memory_note(note.into());
    ui.set_memory_action(action.into());
    ui.set_card_zones(i32::from(state.graphics));
    ui.set_engine_running(system::running());
    ui.set_carousel_note(ride_note(&app.config).into());
    // Passar por todos os programas abertos é a parte cara da olhada.
    if app.looks.is_multiple_of(RIVALS) {
        ui.set_rival(system::rival().map(|name| format!("O {name} está aberto. Feche-o para as luzes não ficarem trocando.")).unwrap_or_default().into());
    }
    app.looks = app.looks.wrapping_add(1);
    if state != app.state {
        let everything = app.everything();
        if app.config.match_state(&state) {
            app.dirty = true;
        }
        let kept: Vec<u32> = app.chosen.iter().copied().filter(|id| app.config.part(*id).is_some()).collect();
        app.chosen = if everything || kept.is_empty() { app.all() } else { kept };
        app.state = state;
        refresh(ui, app);
    }
}

/// Os cartões de preset à vista, cada um tocando o que guarda.
fn animate_presets(ui: &AppWindow, app: &mut App) {
    let scale = ui.window().scale_factor();
    let columns = ui.get_preset_columns().max(1) as usize;
    let wide = (ui.window().size().width as f32 / scale - 32.0 - (columns as f32 - 1.0) * 12.0) / columns as f32 - 12.0;
    let row = wide * 0.55 + 70.0;
    let first = (ui.get_presets_top() / row).floor().max(0.0) as usize * columns;
    let last = first + ((ui.get_presets_height() / row).ceil() as usize + 1) * columns;
    let size = ((wide * scale).round().max(80.0) as u32, (wide * 0.55 * scale).round().max(44.0) as u32);
    let mut pictures = Vec::new();
    for i in first..last.min(app.config.presets.len()) {
        let mut leds = Vec::new();
        app.config.play_groups(&app.config.presets[i].groups, now(), &app.senses.live, |p, l| leds.push((p.id, l.to_vec())));
        pictures.extend(app.stage.portrait(EXAMPLES + i, &app.config, &leds, size, 1400.0).map(|picture| (i, picture)));
    }
    for (i, picture) in pictures {
        if let Some(item) = app.presets.row_data(i) {
            app.presets.set_row_data(i, PresetItem { picture, ..item });
        }
    }
}

/// Os dois modos do carrossel funcionando com os presets da pessoa: o gabinete passa de um para o outro como o de verdade, e a
/// fila mostra quem é o da vez.
fn animate_examples(ui: &AppWindow, app: &mut App) {
    let (factor, time, live) = (ui.window().scale_factor(), now(), &app.senses.live);
    let points = |(w, h): (f32, f32)| ((w * factor).round().max(8.0) as u32, (h * factor).round().max(4.0) as u32);
    let (since, last) = app.playing;
    let past = (time - since).max(0.0);
    let turn = (past / PACE) as u64;
    let k = ((past % PACE) / FADE).min(1.0) as f32;
    let mut pictures = [None, None];
    for (picture, shuffle) in pictures.iter_mut().zip([false, true]) {
        let at = |turn: u64| example(turn, app.samples.len(), shuffle).0;
        let (old, new) = (&app.samples[at(turn.saturating_sub(1))], &app.samples[at(turn)]);
        let mut leds = Vec::new();
        app.config.play_between(&old.groups, &new.groups, k * k * (3.0 - 2.0 * k), time, live, |p, l| leds.push((p.id, l.to_vec())));
        *picture = app.stage.portrait(usize::from(shuffle), &app.config, &leds, points(EXAMPLE), 1270.0);
    }
    let (w, h) = points((ui.get_film_frame(), 14.0));
    let mut ribbons = Vec::new();
    for p in &app.samples {
        // Cada grupo do preset toca num pedaço da fita.
        let mut leds = [[0.0; 3]; 24];
        for (g, leds) in p.groups.iter().zip(leds.chunks_mut(24usize.div_ceil(p.groups.len().max(1)))) {
            match g.scene.own.and_then(|id| app.config.own(id)) {
                Some(own) => own.render(time - g.since, live, leds),
                None => g.scene.effect.render(&g.scene.tune(), time - g.since, live, leds),
            }
            leds.iter_mut().for_each(|c| *c = scale(*c, g.force()));
        }
        ribbons.push(preview::ribbon(&leds, (w as usize, h as usize)));
    }
    let [first, second] = pictures;
    if let (Some(first), Some(second)) = (first, second) {
        ui.set_ordered_picture(first);
        ui.set_drawn_picture(second);
    }
    for (i, lights) in ribbons.into_iter().enumerate() {
        if let Some(item) = app.film.row_data(i) {
            app.film.set_row_data(i, FilmItem { lights, ..item });
        }
    }
    if last != Some(turn) {
        let shown = |shuffle| {
            let (at, passed) = example(turn, app.samples.len(), shuffle);
            ExampleTurn { at: at as i32, passed: list(passed) }
        };
        ui.set_ordered(shown(false));
        ui.set_drawn(shown(true));
        app.playing.1 = Some(turn);
    }
}

/// A luz de agora embaixo de cada botão de peças e, a última, a da aba dos efeitos.
fn glows(app: &App) -> Vec<Image> {
    let colors = |ids: &[u32]| -> Vec<Color> {
        let all: Vec<Color> = app.shown.iter().filter(|(id, _)| ids.contains(id)).flat_map(|(_, l)| l.iter().copied()).collect();
        (0..24.min(all.len())).map(|i| all[i * all.len() / 24.min(all.len())]).collect()
    };
    app.sets().iter().map(|(_, ids)| ids.as_slice()).chain([app.chosen.as_slice()]).map(|ids| preview::glow(&colors(ids))).collect()
}

/// Os cartões de efeito que precisam de outro desenho.
fn cards(ui: &AppWindow, app: &App) -> Vec<(usize, EffectItem)> {
    let back = ui.global::<Theme>().get_solid();
    let page = Rgb(back.red(), back.green(), back.blue()).color();
    let (scene, time) = (app.group().scene, now() - app.group().since);
    let first = (ui.get_list_top() / ROW).floor().max(0.0) as usize * 2;
    let last = first + ((ui.get_list_height() / ROW).ceil() as usize + 1) * 2;
    let mut fresh = Vec::new();
    for (i, choice) in app.listed().into_iter().enumerate() {
        let (animated, active) = match choice {
            Choice::Ready(effect) => (effect.traits().animated, scene.own.is_none() && effect == scene.effect),
            Choice::Own(id) => (true, scene.own == Some(id)),
        };
        let old = app.effects.row_data(i).unwrap_or_default();
        // Só se redesenha o que está à vista, e o parado só quando algo muda nele.
        if (first..last).contains(&i) && (animated || active || old.active || old.thumb.size().width == 0) || active != old.active {
            let live = &app.senses.live;
            let thumb = preview::card(active, page, |leds| match choice {
                Choice::Ready(effect) => effect.render(&scene.tune_of(effect), time, live, leds),
                Choice::Own(id) => {
                    if let Some(own) = app.config.own(id) {
                        own.render(time, live, leds);
                    }
                }
            });
            fresh.push((i, EffectItem { thumb, active, ..old }));
        }
    }
    fresh
}

/// Um quadro do gabinete.
fn picture(ui: &AppWindow, app: &mut App) -> Option<Image> {
    let scale = ui.window().scale_factor();
    let size = ((app.area.0 * scale).round() as u32, (app.area.1 * scale).round() as u32);
    if size.0 < 16 || size.1 < 16 {
        return None;
    }
    let leds = app.spotlight();
    // Nas luzes, quem foi escolhido fica aceso e o resto escurece; o contorno é da montagem, em que se mexe numa peça só.
    let outlined = if app.page != BUILD || app.stage.focused() { &[][..] } else { &app.chosen };
    app.stage.draw(&app.config, &leds, outlined, size, scale)
}

/// O quadro na tela, e o que muda com ele.
fn show_stage(ui: &AppWindow, app: &App, picture: Option<Image>) {
    if let Some(picture) = picture {
        ui.set_scene(picture);
    }
    let name = match app.stage.under(&app.config) {
        Some(Under::Part(id)) => app.config.part(id).map(|p| p.name.clone()).unwrap_or_default(),
        Some(Under::Item(item)) => ITEMS[item].kind.into(),
        None => String::new(),
    };
    ui.set_hovered(name.into());
    ui.set_look_away(app.stage.away());
    ui.set_look_close(app.stage.focused());
    ui.set_look_back(if app.stage.home().is_some() { "Placa-mãe" } else { "Gabinete inteiro" }.into());
    ui.set_door_open(app.stage.open);
}

/// Com uma tela por cima, o que está atrás fica parado; mas primeiro ele aparece.
fn behind(ui: &AppWindow, app: &App) -> bool {
    ui.get_dialog() != 0 && app.ticks >= 6
}

/// Daqui a quanto tempo a tela de agora precisa andar de novo.
fn pace(ui: &AppWindow, app: &App) -> Duration {
    match app.page {
        _ if ui.get_dialog() == updates::UPDATES => TICK,
        _ if behind(ui, app) => REST,
        LIGHTS | BUILD if app.stage.moving() => HALF,
        LIGHTS | BUILD => TICK,
        PRESETS => TURNS,
        _ => REST,
    }
}

fn animate(ui: &AppWindow, app: &mut App) {
    app.ticks += 1;
    if app.ride() {
        let chosen = app.chosen.clone();
        app.choose(&chosen);
        refresh(ui, app);
    }
    let page = if behind(ui, app) { -1 } else { app.page };
    if ui.get_dialog() == updates::UPDATES {
        updates::draw(ui, app, TICK.as_secs_f32());
    }
    if page == PRESETS && app.ticks % 2 == 1 {
        let presets = &app.config.presets;
        let hears = app.config.own.iter().any(Own::hears);
        app.senses.update(hears, |e| presets.iter().any(|p| p.groups.iter().any(|g| g.scene.effect == e)), TURNS.as_secs_f32() * 2.0);
        animate_presets(ui, app);
    }
    if page == PRESETS && app.ticks % 2 == 0 {
        animate_examples(ui, app);
    }
    if page == LIGHTS {
        let config = &app.config;
        let (family, mine) = (app.family, app.mine);
        let hears = config.listens() || mine && config.own.iter().any(Own::hears);
        app.senses.update(hears, |e| !mine && family == Family::Reactive || config.uses(|used| used == e), TICK.as_secs_f32());
    }
    // Primeiro as contas, e a tela só no fim: tudo o que muda sai num desenho só.
    if page == LIGHTS || page == BUILD {
        let scene = picture(ui, app);
        let (glows, cards) = if page == LIGHTS && app.ticks % 2 == 1 { (glows(app), cards(ui, app)) } else { Default::default() };
        show_stage(ui, app, scene);
        if let Some((pulse, buttons)) = glows.split_last() {
            ui.set_pulse(pulse.clone());
            buttons.iter().enumerate().take(app.glows.row_count()).for_each(|(i, glow)| app.glows.set_row_data(i, glow.clone()));
        }
        cards.into_iter().for_each(|(i, card)| app.effects.set_row_data(i, card));
    }
    if app.looked.elapsed() >= LOOK {
        app.looked = Instant::now();
        look_around(ui, app);
        if (app.page == SETTINGS || !ui.get_fan_known()) && app.looks % 2 == 0 {
            system::tell(MSG_FANS, 0);
        }
        if app.page == BUILD && Instant::now() > app.remind {
            show_badges(app);
        }
        // Sem conseguir ler agora, fica com o que tem e tenta de novo na próxima volta.
        let (changed, stamp) = (!app.dirty && modified() != app.known, modified());
        if let Some(config) = changed.then(|| Config::read(&Config::path())).flatten() {
            app.known = stamp;
            app.config = config;
            app.riding = None;
            app.ride();
            let chosen = app.chosen.clone();
            app.choose(&chosen);
            refresh(ui, app);
        }
    }
}

fn show_badges(app: &mut App) {
    system::tell(MSG_FIND, FIND_ALL);
    app.remind = Instant::now() + Duration::from_secs(12);
}

fn save(app: &mut App) {
    let (lights, window) = (std::mem::take(&mut app.dirty), std::mem::take(&mut app.moved));
    if (lights || window) && app.config.save(&Config::path()).is_ok() {
        app.known = modified();
        if lights {
            system::tell(MSG_RELOAD, 0);
        }
    }
}

/// O que só dá para fazer com a janela já na tela: a sombra, e acompanhar onde ela fica.
fn follow_window(ui: &AppWindow, app: &Rc<RefCell<App>>) {
    let (weak, app) = (ui.as_weak(), app.clone());
    let _ = slint::spawn_local(async move {
        use slint::winit_030::{EventResult, winit::event::{ElementState, WindowEvent}};
        let Some(ui) = weak.upgrade() else { return };
        if ui.window().winit_window().await.is_err() {
            return;
        }
        frame::add_shadow(ui.window());
        updates::listen(&ui, &app);
        let show = |ui: &AppWindow| {
            let (size, scale) = (ui.window().size(), ui.window().scale_factor());
            ui.set_is_maximized(frame::is_maximized(ui.window()));
            ui.set_window_size(format!("{:.0} × {:.0}", size.width as f32 / scale, size.height as f32 / scale).into());
        };
        show(&ui);
        let settled = Timer::default();
        let mouse = std::cell::Cell::new((0.0, 0.0));
        ui.window().on_winit_window_event(move |window, event| {
            // Um campo de texto só sabe que clicaram fora dele se alguém contar.
            match event {
                WindowEvent::CursorMoved { position, .. } => {
                    let at = position.to_logical::<f32>(f64::from(window.scale_factor()));
                    mouse.set((at.x, at.y));
                }
                WindowEvent::MouseInput { state: ElementState::Pressed, .. } => {
                    if let Some(ui) = weak.upgrade() {
                        let pointer = ui.global::<Pointer>();
                        pointer.set_x(mouse.get().0);
                        pointer.set_y(mouse.get().1);
                        pointer.set_presses(pointer.get_presses().wrapping_add(1));
                    }
                }
                // Rolou: o botão da dica saiu de baixo do mouse.
                WindowEvent::MouseWheel { .. } => {
                    if let Some(ui) = weak.upgrade() {
                        ui.global::<Tips>().invoke_hush();
                    }
                }
                _ => {}
            }
            if let (WindowEvent::Resized(_) | WindowEvent::Moved(_), Some(ui)) = (event, weak.upgrade()) {
                show(&ui);
                let (weak, app) = (weak.clone(), app.clone());
                // Guarda assim que ela para, sem esperar fechar: o PC pode desligar antes.
                settled.start(TimerMode::SingleShot, SETTLED, move || {
                    if let (Some(ui), Ok(mut app)) = (weak.upgrade(), app.try_borrow_mut()) {
                        let place = frame::place(ui.window(), app.config.window);
                        if place.is_some() && place != app.config.window {
                            app.config.window = place;
                            app.moved = true;
                        }
                    }
                });
            }
            EventResult::Propagate
        });
    });
}

fn main() -> Result<(), slint::PlatformError> {
    if let Some(code) = remote::run() {
        std::process::exit(code);
    }
    // Sem janela: a conferência da versão recém-instalada, o "Depois" da notificação e a procura que o motor pede.
    if std::env::args().any(|a| a == update::CHECK_ARG) || single::later() {
        return Ok(());
    }
    if std::env::args().any(|a| a == LOOK_ARG) {
        updates::look_quietly();
        return Ok(());
    }
    single::wait_for_previous();
    let ask = single::asked();
    if !single::only_one(ask) {
        return Ok(());
    }
    update::clean();
    // Já havia configuração: quem abre agora não é uma instalação do zero.
    let old = Config::path().exists();
    let config = Config::load(&Config::path());
    let _ = config.save(&Config::path());
    system::start_engine();
    system::mend_autostart();

    let mut stage = Stage::default();
    stage.prepare();
    let ui = AppWindow::new()?;
    ui.set_caption(system::title().into());
    let effects = Rc::new(VecModel::default());
    ui.set_effects(ModelRc::from(effects.clone()));
    let sets = Rc::new(VecModel::default());
    ui.set_sets(ModelRc::from(sets.clone()));
    let glows = Rc::new(VecModel::default());
    ui.set_glows(ModelRc::from(glows.clone()));
    let presets = Rc::new(VecModel::default());
    ui.set_presets(ModelRc::from(presets.clone()));
    let film = Rc::new(VecModel::default());
    ui.set_film(ModelRc::from(film.clone()));
    frame::restore(ui.window(), config.window, config.centered);
    let app = Rc::new(RefCell::new(App {
        known: modified(),
        config,
        chosen: Vec::new(),
        family: Family::Simple,
        mine: false,
        editing: false,
        layer: 0,
        hits: Vec::new(),
        color: 0,
        brush: Rgb(255, 80, 16),
        asking: (0, 0),
        hue: 0.0,
        dirty: false,
        moved: false,
        page: LIGHTS,
        ticks: 0,
        looked: Instant::now(),
        looks: 0,
        peeked: Instant::now(),
        unseen: false,
        watched: Instant::now(),
        stage,
        lit: 0.0,
        area: (0.0, 0.0),
        caption: Default::default(),
        riding: None,
        before: None,
        presets: presets.clone(),
        samples: Vec::new(),
        playing: (now(), None),
        film: film.clone(),
        sets: sets.clone(),
        glows: glows.clone(),
        shown: Vec::new(),
        faded: Vec::new(),
        painted: Instant::now(),
        senses: Senses::default(),
        state: State::default(),
        effects,
        remind: Instant::now(),
    }));
    ui.set_palettes(list(
        PALETTES.map(|(name, colors)| PaletteItem { name: name.into(), strip: preview::strip(&colors.iter().map(|c| c.color()).collect::<Vec<_>>()) }).to_vec(),
    ));
    ui.set_shapes(names_of(Shape::ALL));
    ui.set_motions(names_of(Motion::ALL));
    ui.set_beats(names_of(Beat::ALL));
    ui.set_blends(names_of(Blend::ALL));
    ui.set_version(update::current().into());
    ui.set_autostart(system::autostart());
    ui.set_folder(Config::folder().to_string_lossy().as_ref().into());
    ui.set_fan_supported(rgb_hw::fan::known());
    {
        let mut app = app.borrow_mut();
        app.ride();
        app.choose(&[]);
        refresh(&ui, &mut app);
        look_around(&ui, &mut app);
        // A janela já nasce na cor certa: só a troca feita com ela aberta é gradual.
        let theme = ui.global::<Theme>();
        theme.set_tone(if theme.get_dark() { 1.0 } else { 0.0 });
    }

    // Cada ação mexe no programa e devolve o resultado para a tela; `true` manda gravar.
    let ticker = Rc::new(Timer::default());
    // Mexeram na janela: o próximo passo vem logo. Quem já vai andar logo não é adiado, senão uma fila de movimentos o seguraria.
    let stir = {
        let ticker = ticker.clone();
        move |over: Duration| {
            if ticker.interval() > over {
                ticker.set_interval(HALF);
            }
        }
    };
    let act = {
        let (weak, app, stir) = (ui.as_weak(), app.clone(), stir.clone());
        move |save: bool, change: &dyn Fn(&mut App)| {
            let mut app = app.borrow_mut();
            change(&mut app);
            app.dirty |= save;
            if let Some(ui) = weak.upgrade() {
                refresh(&ui, &mut app);
            }
            stir(TURNS);
        }
    };
    macro_rules! wire {
        ($save:literal, $on:ident, |$app:ident $(, $arg:ident : $kind:ty)*| $body:expr) => {{
            let act = act.clone();
            ui.$on(move |$($arg: $kind),*| act($save, &|$app: &mut App| { $body; }));
        }};
    }
    wire!(true, on_on_changed, |app, on: bool| app.config.on = on);
    wire!(true, on_brightness_changed, |app, v: f32| app.config.brightness = v.round() as u8);

    // Escolher peças não muda luz nenhuma.
    wire!(false, on_page_changed, |app, page: i32| app.go(page));
    {
        let (act, weak) = (act.clone(), ui.as_weak());
        ui.on_stage_clicked(move |x, y, wide| {
            let Some(scale) = weak.upgrade().map(|ui| ui.window().scale_factor()) else { return };
            act(false, &|app: &mut App| {
                // Um toque rápido chega antes do quadro que diria o que há ali.
                app.stage.find((x * scale, y * scale));
                app.click(wide);
            });
        });
    }
    wire!(false, on_set_clicked, |app, at: i32, wide: bool| app.click_set(at as usize, wide));
    wire!(false, on_look_home, |app| {
        app.go_back();
        if app.page != BUILD {
            app.choose(&[])
        }
    });
    wire!(false, on_look_turned, |app, by: i32| app.turn(by));
    wire!(false, on_look_folded, |app, on: bool| (app.config.folded, app.moved) = (on, true));
    wire!(false, on_door_toggled, |app| app.stage.open = !app.stage.open);
    wire!(false, on_family_changed, |app, at: i32| match Family::ALL.get(at as usize) {
        Some((family, _)) => (app.family, app.mine) = (*family, false),
        None => app.mine = true,
    });
    wire!(true, on_sync_all, |app| {
        // A cena que vale para todas é a da peça que está escolhida.
        let mut ids = app.chosen.clone();
        ids.extend(app.all().into_iter().filter(|id| !app.chosen.contains(id)));
        app.stop_ride();
        app.config.join(&ids);
        app.choose(&[])
    });
    wire!(true, on_sync_chosen, |app| app.change(|_| ()));

    wire!(true, on_effect_picked, |app, at: i32| {
        let choice = app.listed()[at as usize];
        app.play(choice)
    });
    wire!(true, on_level_changed, |app, v: f32| app.change(|g| g.level = v.round() as u8));
    wire!(true, on_lit_toggled, |app| app.change(|g| g.off = !g.off));
    wire!(true, on_own_created, |app| {
        let id = app.config.invent(None);
        app.play(Choice::Own(id));
        (app.mine, app.editing) = (true, true)
    });
    wire!(true, on_own_copied, |app| {
        let id = app.config.invent(app.own().map(|o| o.id));
        app.play(Choice::Own(id));
    });
    wire!(true, on_own_edited, |app, at: i32| {
        let choice = app.listed()[at as usize];
        app.play(choice);
        app.editing = true
    });
    wire!(false, on_own_closed, |app| app.editing = false);
    wire!(true, on_own_removed, |app| {
        if let Some(id) = app.own().map(|o| o.id) {
            app.stop_ride();
            app.config.forget(id);
        }
        app.editing = false
    });
    wire!(false, on_layer_picked, |app, at: i32| {
        app.layer = at as usize;
        app.pick(0)
    });
    wire!(true, on_layer_added, |app| {
        app.edit_own(|own, _| own.layers.push(Layer::default()));
        app.layer = app.own().map_or(0, |o| o.layers.len() - 1);
        app.pick(0)
    });
    wire!(true, on_layer_removed, |app| {
        app.edit_own(|own, at| drop(own.layers.remove(at)));
        app.layer = app.layer.saturating_sub(1);
        app.pick(0)
    });
    wire!(true, on_shape_picked, |app, at: i32| app.edit_layer(|l| l.shape = Shape::ALL[at as usize].0));
    wire!(true, on_motion_picked, |app, at: i32| app.edit_layer(|l| l.motion = Motion::ALL[at as usize].0));
    wire!(true, on_beat_picked, |app, at: i32| app.edit_layer(|l| l.beat = Beat::ALL[at as usize].0));
    wire!(true, on_blend_picked, |app, at: i32| app.edit_layer(|l| l.blend = Blend::ALL[at as usize].0));
    wire!(true, on_count_changed, |app, v: f32| app.edit_layer(|l| l.count = (v.round() as u8).clamp(*COUNT.start(), *COUNT.end())));
    wire!(true, on_hearing_changed, |app, v: f32| app.edit_layer(|l| l.hearing = v.round() as u8));
    wire!(true, on_boost_changed, |app, v: f32| app.config.boost = v.round().clamp(0.0, 100.0) as u8);
    wire!(true, on_night_changed, |app, on: bool| app.config.night.on = on);
    wire!(true, on_night_level_changed, |app, v: f32| app.config.night.level = v.round() as u8);
    wire!(true, on_night_moved, |app, which: i32, by: i32| {
        let night = &mut app.config.night;
        let hour = if which == 0 { &mut night.from } else { &mut night.to };
        *hour = (i32::from(*hour) + by).rem_euclid(24) as u8
    });
    {
        let (act, weak, app) = (act.clone(), ui.as_weak(), app.clone());
        ui.on_found_picked(move |at| {
            let what = app.borrow().hits.get(at as usize).map(|h| h.what);
            let asked = if let Some(Found::Ask(ask)) = what { Some(ask) } else { None };
            if let (Some(ask), Some(ui)) = (asked, weak.upgrade()) {
                updates::run(&ui, &app, ask);
            }
            if let (Some(Found::Setting(section)), Some(ui)) = (what, weak.upgrade()) {
                ui.set_section(section);
            }
            act(asked.is_none(), &|app: &mut App| app.open_found(at as usize));
        });
    }
    {
        // O nome não é reescrito enquanto a pessoa digita.
        let app = app.clone();
        ui.on_own_named(move |text| {
            let mut app = app.borrow_mut();
            let name: String = text.trim().chars().take(40).collect();
            if !name.is_empty() {
                app.edit_own(|own, _| own.name = name);
                app.dirty = true;
            }
        });
    }
    {
        let act = act.clone();
        ui.on_search_changed(move |text| act(false, &|app: &mut App| app.hits = search::search(&app.config, &text)));
    }
    wire!(true, on_palette_picked, |app, at: i32| {
        let colors = PALETTES[at as usize].1;
        if app.painting() {
            // Na pintura, a paleta vira um degradê do primeiro ao último LED.
            return app.repaint(|leds| {
                let last = leds.len().max(2) - 1;
                for (i, led) in leds.iter_mut().enumerate() {
                    let at = i as f32 / last as f32 * (colors.len() - 1) as f32;
                    let from = (at as usize).min(colors.len() - 2);
                    // Na soma da luz, e não dos números: assim o meio entre duas cores não escurece.
                    let light = |c: Rgb| c.color().map(|v| v.powf(2.2));
                    let blend = mix(light(colors[from]), light(colors[from + 1]), at - from as f32);
                    *led = Rgb::from_color(blend.map(|v| v.powf(1.0 / 2.2)));
                }
            });
        }
        let max = if app.own().is_some() { 6 } else { app.effect().traits().colors.1 };
        app.edit(|t| t.colors = PALETTES[at as usize].1.iter().copied().take(max).collect());
        app.pick(0)
    });
    wire!(true, on_shade_picked, |app, at: i32| {
        if let Some(color) = app.shades().get(at as usize) {
            app.paint(color.color());
            app.look_at_color();
        }
    });
    wire!(true, on_favor_toggled, |app| app.config.favor(app.picked()));
    wire!(true, on_led_painted, |app, at: i32| {
        let brush = app.brush;
        app.repaint(|leds| if let Some(led) = leds.get_mut(at as usize) { *led = brush })
    });
    wire!(true, on_canvas_filled, |app| {
        let brush = app.brush;
        app.repaint(|leds| leds.fill(brush))
    });
    wire!(false, on_led_taken, |app, at: i32| {
        if let Some(color) = app.canvas().0.get(at as usize) {
            app.brush = *color;
            app.look_at_color();
        }
    });
    wire!(false, on_color_picked, |app, at: i32| app.pick(at as usize));
    wire!(true, on_color_added, |app| {
        let last = app.picked();
        app.edit(|t| t.colors.push(last));
        app.pick(app.tune().colors.len() - 1)
    });
    wire!(true, on_color_removed, |app| {
        let at = app.color;
        app.edit(|t| {
            if at < t.colors.len() {
                t.colors.remove(at);
            }
        });
        app.pick(at.saturating_sub(1))
    });
    wire!(true, on_hue_changed, |app, hue: f32| {
        app.hue = hue.min(0.999);
        let (_, s, v) = app.picked().hsv();
        // De um cinza ou preto não se vê o tom: ele nasce cheio.
        let (s, v) = (if s == 0.0 { 1.0 } else { s }, if v == 0.0 { 1.0 } else { v });
        app.paint(hsv(app.hue, s, v))
    });
    wire!(true, on_shade_changed, |app, s: f32, v: f32| app.paint(hsv(app.hue, s, v)));
    wire!(true, on_speed_changed, |app, v: f32| {
        if app.own().is_some() {
            app.edit(|t| t.speed = v.round() as u8)
        } else {
            app.change(|g| g.set_speed(v.round() as u8, now()))
        }
    });
    wire!(true, on_size_changed, |app, v: f32| app.edit(|t| t.size = v.round() as u8));
    wire!(true, on_direction_changed, |app, at: i32| app.edit(|t| t.reverse = at == 1));
    wire!(true, on_travel_changed, |app, at: i32| app.change(|g| g.across = at == 1));
    wire!(true, on_restore, |app| {
        app.change(|g| drop(g.scene.tunes.remove(&g.scene.effect)));
        app.pick(0)
    });
    wire!(true, on_surprise, |app| {
        // O relógio serve de sorteio: ninguém precisa de um melhor aqui.
        let luck = (now() * 1e6) as u64 as usize;
        let animated: Vec<Effect> = Effect::ALL.into_iter().filter(|e| e.traits().animated && e.family() != Family::Reactive && *e != app.effect()).collect();
        let effect = animated[luck % animated.len()];
        app.play(Choice::Ready(effect));
        (app.mine, app.editing) = (false, false);
        let max = effect.traits().colors.1;
        if max >= 2 {
            app.edit(|t| t.colors = PALETTES[luck / 97 % PALETTES.len()].1.iter().copied().take(max).collect());
        }
        app.family = effect.family();
        app.pick(0)
    });

    wire!(true, on_mirrored_changed, |app, at: i32| app.config.set_mirrored(at == 1));
    wire!(true, on_piece_port_changed, |app, at: i32| app.config.plug(app.chosen[0], PORTS[at as usize]));
    wire!(true, on_piece_leds_changed, |app, v: f32| {
        let leds = v.round() as u16;
        if app.config.mirrored {
            // Uma quantidade só para todas.
            app.config.parts.iter_mut().filter(|p| p.wired()).for_each(|p| p.leds = leds);
        }
        app.alter(|p| p.leds = leds)
    });
    wire!(true, on_piece_moved, |app, by: i32| {
        let wired: Vec<usize> = app.config.parts.iter().enumerate().filter(|(_, p)| p.wired()).map(|(i, _)| i).collect();
        let id = app.chosen[0];
        if let Some(at) = wired.iter().position(|i| app.config.parts[*i].id == id) {
            if let Some(to) = at.checked_add_signed(by as isize).filter(|to| *to < wired.len()) {
                app.config.parts.swap(wired[at], wired[to]);
                app.config.line_up();
            }
        }
    });
    wire!(false, on_piece_found, |app| {
        system::tell(MSG_FIND, app.chosen[0] as usize);
        app.remind = Instant::now() + Duration::from_millis(4200)
    });
    wire!(false, on_order_asked, |app| app.ask_order(1, 0));
    wire!(true, on_order_seen, |app, color: i32| app.answer(color as usize));
    wire!(false, on_order_dropped, |app| app.drop_question());
    wire!(true, on_order_automatic, |app| app.config.set_order(app.chosen[0], None));
    wire!(true, on_outlet_toggled, |app, outlet: i32, on: bool| app.use_outlet(outlet as u8, on));
    wire!(false, on_outlet_picked, |app, outlet: i32| {
        app.drop_question();
        if let Some(part) = app.config.parts.iter().find(|p| p.kind == Kind::Plain && i32::from(p.first) == outlet) {
            app.chosen = vec![part.id];
        }
    });
    wire!(false, on_look_changed, |app, at: i32| {
        app.config.theme = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark][at as usize];
        app.moved = true
    });
    wire!(true, on_tray_changed, |app, on: bool| app.config.tray = on);
    wire!(true, on_rest_changed, |app, on: bool| app.config.rest_with_screen = on);
    wire!(true, on_on_exit_changed, |app, at: i32| app.config.dark_on_exit = at == 1);
    wire!(true, on_on_shutdown_changed, |app, at: i32| app.config.dark_on_shutdown = Some(at == 1));
    wire!(true, on_opening_changed, |app, at: i32| app.config.centered = at == 1);

    wire!(true, on_preset_worn, |app, at: i32| app.wear(at as usize));
    wire!(true, on_preset_ridden, |app, at: i32| {
        let p = &mut app.config.presets[at as usize];
        p.rides = !p.rides;
        if app.config.carousel.on {
            app.config.ride(true, now());
            app.riding = None
        }
    });
    wire!(true, on_preset_overwritten, |app, at: i32| app.config.presets[at as usize].groups.clone_from(&app.config.groups.clone()));
    wire!(true, on_preset_removed, |app, at: i32| {
        app.config.presets.remove(at as usize);
        if app.config.carousel.on {
            app.config.ride(true, now());
            app.riding = None
        }
    });
    {
        let (weak, app) = (ui.as_weak(), app.clone());
        ui.on_preset_shared(move |at| {
            let app = app.borrow();
            if let (Some(ui), Some(p)) = (weak.upgrade(), app.config.presets.get(at as usize)) {
                files::send(&ui, Album::of(&app.config, &[at as usize]), p.name.clone(), format!("{} foi salvo num arquivo.", p.name));
            }
        });
    }
    {
        let (weak, app) = (ui.as_weak(), app.clone());
        ui.on_presets_shared(move || {
            let app = app.borrow();
            let n = app.config.presets.len();
            if let Some(ui) = weak.upgrade() {
                let all: Vec<usize> = (0..n).collect();
                files::send(&ui, Album::of(&app.config, &all), "Meus presets".into(), format!("{} num arquivo.", if n == 1 { "1 preset salvo".into() } else { format!("{n} presets salvos") }));
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_presets_wanted(move || if let Some(ui) = weak.upgrade() { files::bring(&ui) });
    }
    {
        let (act, weak) = (act.clone(), ui.as_weak());
        ui.on_presets_arrived(move || {
            let (Some(album), Some(ui)) = (files::arrived(), weak.upgrade()) else { return };
            let came = std::cell::Cell::new(0);
            act(true, &|app: &mut App| {
                came.set(app.config.adopt(album.clone()));
                if app.config.carousel.on {
                    app.config.ride(true, now());
                    app.riding = None;
                }
            });
            let n = came.get();
            let text = if n == 0 { "Não cabe mais nenhum preset.".into() } else { format!("{} {}.", counted(n), if n == 1 { "importado" } else { "importados" }) };
            ui.invoke_noticed(text.into(), n == 0);
        });
    }
    {
        let (weak, timer) = (ui.as_weak(), Timer::default());
        ui.on_noticed(move |text, bad| {
            let Some(ui) = weak.upgrade() else { return };
            ui.set_notice(text);
            ui.set_notice_bad(bad);
            let weak = weak.clone();
            timer.start(TimerMode::SingleShot, NOTICE, move || if let Some(ui) = weak.upgrade() { ui.set_notice(Default::default()) });
        });
    }
    wire!(true, on_carousel_changed, |app, on: bool| {
        app.config.on |= on;
        app.config.ride(on, now());
        app.riding = None
    });
    wire!(true, on_carousel_every_changed, |app, at: i32| {
        app.config.carousel.every = EVERY[at as usize];
        app.config.ride(app.config.carousel.on, now());
        app.riding = None
    });
    wire!(true, on_carousel_order_changed, |app, at: i32| {
        app.config.carousel.shuffle = at == 1;
        app.config.ride(app.config.carousel.on, now());
        app.riding = None
    });
    {
        let act = act.clone();
        ui.on_preset_named(move |at, name| {
            let name: String = name.trim().chars().take(40).collect();
            act(true, &|app: &mut App| {
                if let Some(p) = app.config.presets.get_mut(at as usize).filter(|_| !name.is_empty()) {
                    p.name.clone_from(&name);
                }
            });
        });
    }
    {
        // Guardar leva para os cartões, com o nome novo pronto para ser trocado.
        let (act, weak) = (act.clone(), ui.as_weak());
        ui.on_preset_kept(move || {
            act(true, &|app: &mut App| {
                app.config.keep();
                app.page = PRESETS;
            });
            if let Some(ui) = weak.upgrade() {
                ui.set_naming(ui.get_presets().row_count() as i32 - 1);
            }
        });
    }
    macro_rules! window {
        ($on:ident, |$ui:ident $(, $arg:ident : $kind:ty)*| $body:expr) => {{
            let weak = ui.as_weak();
            ui.$on(move |$($arg: $kind),*| {
                if let Some($ui) = weak.upgrade() {
                    $body;
                }
            });
        }};
    }
    window!(on_title_pressed, |ui| frame::press(ui.window()));
    window!(on_minimize, |ui| ui.window().set_minimized(true));
    window!(on_toggle_maximize, |ui| frame::toggle(ui.window()));
    window!(on_shut, |ui| drop(ui.hide()));
    window!(on_resize_window, |ui, edge: i32| frame::resize(ui.window(), edge));
    window!(on_window_centered, |ui| frame::recenter(ui.window(), false));
    window!(on_window_restored, |ui| frame::recenter(ui.window(), true));
    ui.on_folder_opened(|| frame::open(&Config::folder()));
    ui.on_windows_colors_opened(|| frame::open("ms-settings:colors".as_ref()));
    ui.on_engine_restarted(|| drop(std::thread::spawn(system::restart_engine)));
    {
        // O campo não é reescrito enquanto a pessoa digita: só a cor pronta conta.
        let (weak, app) = (ui.as_weak(), app.clone());
        ui.on_hex_typed(move |text| {
            if let (Some(color), Some(ui)) = (Rgb::parse(&text), weak.upgrade()) {
                let mut app = app.borrow_mut();
                app.paint(color.color());
                let at = app.color;
                app.pick(at);
                app.dirty = true;
                refresh(&ui, &mut app);
            }
        });
    }
    // O mouse no gabinete não passa pelo `refresh`: são muitos por segundo, e o próximo quadro já mostra.
    macro_rules! hand {
        ($on:ident, |$app:ident, $ui:ident $(, $arg:ident)*| $body:expr) => {{
            let (weak, app, stir) = (ui.as_weak(), app.clone(), stir.clone());
            ui.$on(move |$($arg: f32),*| {
                stir(HALF);
                // Chega durante a montagem da tela, às vezes com o programa ocupado: o próximo movimento resolve.
                if let (Some($ui), Ok(mut $app)) = (weak.upgrade(), app.try_borrow_mut()) {
                    let _ = &$ui;
                    $body;
                }
            });
        }};
    }
    hand!(on_stage_resized, |app, ui, width, height| app.area = (width, height));
    hand!(on_stage_dragged, |app, ui, x, y| app.stage.drag(x, y));
    hand!(on_stage_zoomed, |app, ui, by| app.stage.zoom(by));
    hand!(on_stage_pointed, |app, ui, x, y| {
        let scale = ui.window().scale_factor();
        app.stage.point(Some((x * scale, y * scale)))
    });
    hand!(on_stage_left, |app, ui| app.stage.point(None));
    {
        let weak = ui.as_weak();
        let busy = Arc::new(AtomicBool::new(false));
        ui.on_memory_wanted(move || {
            if busy.swap(true, Memory::Relaxed) {
                return;
            }
            let (weak, busy) = (weak.clone(), busy.clone());
            let _ = weak.upgrade_in_event_loop(|ui| ui.set_memory_busy(true));
            std::thread::spawn(move || {
                if system::install_memory() {
                    // O motor abre o ajudante e avisa pelo estado; até lá o botão espera.
                    let began = Instant::now();
                    let ready = |s: State| s.memory && s.helper >= VERSION;
                    while !ready(State::load()) && began.elapsed() < Duration::from_secs(8) {
                        std::thread::sleep(Duration::from_millis(200));
                    }
                }
                busy.store(false, Memory::Relaxed);
                let _ = weak.upgrade_in_event_loop(|ui| ui.set_memory_busy(false));
            });
        });
    }
    ui.on_autostart_changed(system::set_autostart);

    updates::wire(&ui, &app, ask, old);
    follow_window(&ui, &app);
    ticker.start(TimerMode::Repeated, HALF, {
        let (weak, app, ticker) = (ui.as_weak(), app.clone(), Rc::downgrade(&ticker));
        let mut icon = 0.0;
        let mut between = false;
        let mut saved = Instant::now();
        move || {
            let (Some(ui), Some(ticker)) = (weak.upgrade(), ticker.upgrade()) else { return };
            let mut app = app.borrow_mut();
            let scale = ui.window().scale_factor();
            if icon != scale {
                icon = scale;
                system::use_icon(scale);
            }
            if app.peeked.elapsed() >= REST {
                app.peeked = Instant::now();
                // Na Montagem se olha para o gabinete, com a janela atrás do que for: as cores de teste não podem parar.
                app.unseen = frame::hwnd(ui.window()).is_some_and(|w| system::unseen(w, app.page != BUILD));
            }
            let next = if app.unseen {
                REST
            } else {
                // Com a câmera andando, um passo é só do gabinete, e o outro, de tudo.
                between = !between && app.page < 2 && ui.get_dialog() == 0 && app.stage.moving();
                if between {
                    let scene = picture(&ui, &mut app);
                    show_stage(&ui, &app, scene);
                } else {
                    animate(&ui, &mut app);
                }
                pace(&ui, &app)
            };
            if next < REST {
                app.watched = Instant::now();
            } else if app.watched.elapsed() >= ASLEEP {
                app.stage.sleep();
            }
            if (app.dirty || app.moved) && saved.elapsed() >= SAVE {
                saved = Instant::now();
                save(&mut app);
            }
            if ticker.interval() != next {
                ticker.set_interval(next);
            }
        }
    });
    ui.run()?;
    let mut app = app.borrow_mut();
    if app.page == BUILD {
        system::tell(MSG_FIND, 0);
    }
    save(&mut app);
    app.stage.close();
    drop(app);
    single::hush();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_memoria_diz_o_que_falta_e_o_que_fazer() {
        let state = |sticks: &[u8], helper, trouble| State { memory: helper > 0, helper, sticks: sticks.to_vec(), trouble, ..State::default() };
        let (good, text, action) = memory_note(&state(&[8, 8, 8, 8], VERSION, Trouble::Unknown));
        assert_eq!((good, text.as_str(), action), (true, "4 pentes com luz", ""));
        assert_eq!(memory_note(&state(&[8], 2, Trouble::Unknown)), (true, "1 pente com luz".into(), "Atualizar"));
        assert_eq!(memory_note(&State::default()).2, "Ativar");
        for (trouble, action) in [(Trouble::NoDriver, "Tentar de novo"), (Trouble::Blocked, "Tentar de novo"), (Trouble::Busy, ""), (Trouble::NoLight, ""), (Trouble::Unknown, "")] {
            let (good, _, shown) = memory_note(&state(&[], VERSION, trouble));
            assert_eq!((good, shown), (false, action), "{trouble:?}");
        }
    }

    #[test]
    fn todo_botao_de_pecas_leva_a_um_componente_que_existe() {
        for (set, item) in [("Watercooler", "Watercooler"), ("Memória", "Memória"), ("Placa de vídeo", "Placa de vídeo")] {
            let focus = piece_for(set).and_then(Focus::on).unwrap_or_else(|| panic!("{set} não leva a lugar nenhum"));
            assert!(ITEMS[focus.item].kind.contains(item) || ITEMS[focus.item].name.contains(item), "{set} leva a {}", ITEMS[focus.item].kind);
        }
        assert_eq!((piece_for("Tudo"), piece_for("Gabinete"), piece_for("Ventoinhas"), piece_for("Faixa")), (None, None, None, None));
    }
}
