//! O `config.json` do Kage RGB: a janela escreve, o motor lê.
//!
//! O computador é uma lista de peças (ventoinha, bomba, pente, placa). Peças que andam juntas formam um grupo, com uma cena só.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::color::{BLACK, Color, Order, Rgb, badge, mix, scale};
use crate::effect::{Effect, Live, Tune, pace};
use crate::own::{self, Own};
use crate::state::State;

/// O efeito escolhido e os ajustes de cada efeito, que voltam quando a pessoa volta a ele.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Scene {
    pub effect: Effect,
    pub tunes: BTreeMap<Effect, Tune>,
    /// Um efeito montado pela pessoa, no lugar do pronto.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own: Option<u32>,
}

impl Default for Scene {
    fn default() -> Scene {
        Scene { effect: Effect::Rainbow, tunes: BTreeMap::new(), own: None }
    }
}

impl Scene {
    pub fn tune(&self) -> Tune {
        self.tune_of(self.effect)
    }

    pub fn tune_of(&self, effect: Effect) -> Tune {
        self.tunes.get(&effect).map_or_else(|| effect.default_tune(), |t| effect.fit(t.clone()))
    }

    pub fn set_tune(&mut self, tune: Tune) {
        self.tunes.insert(self.effect, self.effect.fit(tune));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Fan,
    Pump,
    Strip,
    Memory,
    /// Só existe em arquivos antigos: esta placa-mãe não tem LED próprio.
    Board,
    Graphics,
    /// Uma saída de 12 V da placa-mãe: a fita inteira tem uma cor só.
    Plain,
}

/// Os números das saídas no chip da placa-mãe: as duas de fita endereçável, D_LED1 e D_LED2, e as de 12 V, com o nome escrito
/// na placa.
pub const STRIPS: [u8; 2] = [5, 6];
pub const PLAIN: [(u8, &str); 3] = [(1, "LED_C1"), (4, "LED_C2"), (2, "LED_CPU")];
/// Quantas cores favoritas a pessoa pode guardar.
pub const FAVORITES: usize = 15;

/// Onde a ventoinha fica no gabinete.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Spot {
    /// No radiador, em cima.
    Top,
    #[default]
    Front,
    /// Na bandeja da placa-mãe, voltada para a porta.
    Side,
    Rear,
    Bottom,
}

impl Spot {
    pub const ALL: [Spot; 5] = [Spot::Top, Spot::Front, Spot::Side, Spot::Rear, Spot::Bottom];
}

/// O que há dentro deste gabinete e se liga num conector de fita, na ordem em que um efeito que passa por tudo anda.
const CASE: [(Kind, Spot, &str); 13] = [
    (Kind::Fan, Spot::Front, "Frente, em cima"),
    (Kind::Fan, Spot::Front, "Frente, no meio"),
    (Kind::Fan, Spot::Front, "Frente, embaixo"),
    (Kind::Fan, Spot::Side, "Lateral, em cima"),
    (Kind::Fan, Spot::Side, "Lateral, embaixo"),
    (Kind::Fan, Spot::Bottom, "Embaixo, atrás"),
    (Kind::Fan, Spot::Bottom, "Embaixo, na frente"),
    (Kind::Fan, Spot::Rear, "Exaustor"),
    (Kind::Fan, Spot::Top, "Radiador, atrás"),
    (Kind::Fan, Spot::Top, "Radiador, no meio"),
    (Kind::Fan, Spot::Top, "Radiador, na frente"),
    (Kind::Pump, Spot::Top, "Bomba"),
    (Kind::Strip, Spot::Front, "Faixa"),
];
/// A numeração da lista acima. Uma configuração mais antiga ganha as peças novas.
const LAYOUT: u8 = 2;

/// O conector de fita da placa-mãe em que a peça está.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Port {
    First,
    Second,
    /// Ainda não se sabe em qual: os dois recebem o mesmo.
    #[default]
    Both,
}

impl Port {
    pub fn covers(self, strip: usize) -> bool {
        matches!((self, strip), (Port::Both, _) | (Port::First, 0) | (Port::Second, 1))
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Part {
    pub id: u32,
    pub kind: Kind,
    pub name: String,
    #[serde(default)]
    pub spot: Spot,
    #[serde(default)]
    pub port: Port,
    /// O primeiro LED dela na fila do conector. No pente de memória, qual dos pentes; na saída de 12 V, o número dela no chip.
    #[serde(default)]
    pub first: u16,
    #[serde(default)]
    pub leds: u16,
}

impl Part {
    /// Está num conector de fita da placa-mãe, e não na própria placa ou na memória.
    pub fn wired(&self) -> bool {
        matches!(self.kind, Kind::Fan | Kind::Pump | Kind::Strip)
    }

    /// A bomba e as ventoinhas do radiador vêm do mesmo aparelho: um cabo só.
    pub fn cooler(&self) -> bool {
        self.kind == Kind::Pump || self.kind == Kind::Fan && self.spot == Spot::Top
    }

    /// Quantos LEDs o efeito pinta nela.
    fn count(&self) -> usize {
        usize::from(self.leds.max(1))
    }

    /// As saídas da placa-mãe que esta peça usa.
    pub fn outlets(&self) -> Vec<u8> {
        match self.kind {
            Kind::Plain => vec![self.first as u8],
            _ if self.wired() => (0..2).filter(|s| self.port.covers(*s)).map(|s| STRIPS[s]).collect(),
            _ => Vec::new(),
        }
    }

    pub fn range(&self) -> std::ops::Range<usize> {
        usize::from(self.first)..usize::from(self.first) + usize::from(self.leds)
    }

    /// Duas peças que recebem os mesmos LEDs mostram sempre a mesma coisa.
    pub fn mirrors(&self, other: &Part) -> bool {
        let (a, b) = (self.range(), other.range());
        let port = (0..2).any(|s| self.port.covers(s) && other.port.covers(s));
        self.wired() && other.wired() && port && a.start < b.end && b.start < a.end
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub scene: Scene,
    /// O efeito passa de uma peça para a outra, em vez de se repetir em cada uma.
    pub across: bool,
    pub parts: Vec<u32>,
    /// O instante zero da animação, no relógio de `now`: a janela e o motor ficam no mesmo ponto dela.
    pub since: f64,
    /// O brilho só destas peças, de 0 a 100, por cima do geral.
    pub level: u8,
    /// Apagadas, sem perder o efeito nem o brilho.
    pub off: bool,
}

impl Default for Group {
    fn default() -> Group {
        Group { scene: Scene::default(), across: false, parts: Vec::new(), since: 0.0, level: 100, off: false }
    }
}

impl Group {
    /// A força da luz destas peças, de 0 a 1.
    pub fn force(&self) -> f32 {
        if self.off { 0.0 } else { f32::from(self.level.min(100)) / 100.0 }
    }

    /// Muda a velocidade sem a animação dar um pulo: ela segue de onde está, noutro ritmo.
    pub fn set_speed(&mut self, speed: u8, now: f64) {
        let mut tune = self.scene.tune();
        self.since = now - (now - self.since) * pace(tune.speed) / pace(speed);
        tune.speed = speed;
        self.scene.set_tune(tune);
    }
}

/// Uma aparência guardada: o que cada peça mostra.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    pub groups: Vec<Group>,
    /// Entra na roda do carrossel.
    pub rides: bool,
}

/// Troca os presets sozinho. Qual é o da vez sai do relógio: a janela e o motor chegam ao mesmo sem se falarem.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Carousel {
    pub on: bool,
    /// Segundos em cada preset.
    pub every: u32,
    pub shuffle: bool,
    /// Quando ele foi ligado.
    pub since: f64,
}

impl Default for Carousel {
    fn default() -> Carousel {
        Carousel { on: false, every: 60, shuffle: false, since: 0.0 }
    }
}

/// O brilho das horas em que a luz incomoda.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Night {
    pub on: bool,
    /// Da hora `from` até a hora `to`, passando ou não pela meia-noite.
    pub from: u8,
    pub to: u8,
    /// Quanto do brilho normal sobra, de 0 (apagado) a 100.
    pub level: u8,
}

impl Default for Night {
    fn default() -> Night {
        Night { on: false, from: 22, to: 7, level: 30 }
    }
}

impl Night {
    pub fn covers(&self, hour: u8) -> bool {
        self.on && if self.from <= self.to { (self.from..self.to).contains(&hour) } else { hour >= self.from || hour < self.to }
    }
}

/// Quanto dura a passagem de um preset para o outro.
pub const FADE: f64 = 1.2;

/// Tamanho e posição da janela, em pontos; a posição, em pixels da tela.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowPlace {
    pub x: i32,
    pub y: i32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

/// As cores da janela.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeChoice {
    /// Segue o modo claro ou escuro do Windows.
    #[default]
    System,
    Light,
    Dark,
}

/// "Depois" no aviso de versão nova: até quando ficar quieto sobre ela.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Snooze {
    pub version: String,
    pub until: u64,
}

/// O relógio que a janela e o motor dividem, em segundos.
pub fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

pub const LEDS: std::ops::RangeInclusive<u16> = 1..=120;
/// O que o chip da placa aceita num conector com folga de velocidade.
pub const LINE: u16 = 300;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(default)]
    layout: u8,
    pub on: bool,
    /// 0 a 100.
    pub brightness: u8,
    pub parts: Vec<Part>,
    pub groups: Vec<Group>,
    /// Os aparelhos ligados aos conectores mostram todos os mesmos LEDs: é o que um controlador de ventoinhas costuma fazer.
    pub mirrored: bool,
    pub presets: Vec<Preset>,
    pub carousel: Carousel,
    /// Os efeitos que a pessoa montou.
    pub own: Vec<Own>,
    pub favorites: Vec<Rgb>,
    /// A ordem das cores das saídas em que a do chip não serve.
    pub orders: BTreeMap<u8, Order>,
    pub night: Night,
    /// O quanto as ventoinhas aceleram além do normal da placa-mãe, de 0 a 100. Menos que o normal não existe.
    pub boost: u8,
    /// Apaga tudo enquanto o monitor está desligado.
    pub rest_with_screen: bool,
    /// Ao fechar o motor, apaga em vez de deixar a cor principal acesa.
    pub dark_on_exit: bool,
    /// O mesmo quando é o PC que desliga. Quem nunca escolheu tem o que vale ao fechar.
    pub dark_on_shutdown: Option<bool>,
    pub tray: bool,
    pub theme: ThemeChoice,
    /// A ficha do componente recolhida, só com o nome.
    pub folded: bool,
    pub window: Option<WindowPlace>,
    /// Abre sempre no meio da tela, em vez de onde ficou.
    pub centered: bool,
    /// Procura versão nova sozinho.
    pub check_updates: bool,
    /// A versão que a pessoa já abriu: se mudou, o Kage RGB acabou de atualizar.
    pub seen_version: String,
    pub snooze: Snooze,
    /// A cena da versão 0.1, que valia para tudo.
    #[serde(skip_serializing)]
    all: Option<Scene>,
    /// Até a 0.9 só havia claro ou escuro.
    #[serde(skip_serializing)]
    dark: Option<bool>,
}

impl Default for Config {
    fn default() -> Config {
        let mut c = Config {
            layout: 0,
            on: true,
            brightness: 80,
            parts: Vec::new(),
            groups: Vec::new(),
            mirrored: true,
            presets: starters(),
            carousel: Carousel::default(),
            own: own::starters(),
            favorites: Vec::new(),
            orders: BTreeMap::new(),
            night: Night::default(),
            boost: 0,
            rest_with_screen: true,
            dark_on_exit: false,
            dark_on_shutdown: None,
            tray: true,
            theme: ThemeChoice::default(),
            folded: false,
            window: None,
            centered: false,
            check_updates: true,
            seen_version: String::new(),
            snooze: Snooze::default(),
            all: None,
            dark: None,
        };
        c.furnish();
        c.tidy();
        c
    }
}

/// Os presets que já vêm prontos. Sem peças: quem aplica põe todas.
fn starters() -> Vec<Preset> {
    let one = |name: &str, effect: Effect, colors: &[Rgb], across: bool| {
        let mut scene = Scene { effect, ..Scene::default() };
        if !colors.is_empty() {
            scene.set_tune(Tune { colors: colors.to_vec(), ..effect.default_tune() });
        }
        Preset { name: name.into(), groups: vec![Group { scene, across, ..Group::default() }], rides: true }
    };
    vec![
        one("Arco-íris", Effect::Rainbow, &[], true),
        one("Brasa", Effect::Fire, &[], false),
        one("Oceano", Effect::Wave, &[Rgb(0, 60, 200), Rgb(0, 160, 220), Rgb(120, 240, 220)], true),
        one("Pôr do sol", Effect::Gradient, &[Rgb(255, 70, 90), Rgb(255, 140, 50), Rgb(130, 60, 200)], true),
        one("Aurora", Effect::Aurora, &[], false),
        one("Kage", Effect::Radiate, &[Rgb(255, 80, 16), Rgb(255, 170, 60)], false),
    ]
}

/// Quantos LEDs uma peça dessas costuma ter.
fn usual(kind: Kind) -> u16 {
    match kind {
        Kind::Strip => 20,
        Kind::Pump => 12,
        Kind::Board | Kind::Plain => 1,
        Kind::Graphics => 3,
        Kind::Fan | Kind::Memory => 8,
    }
}

/// Põe cada peça da lista em um grupo só. A que não está em nenhum entra no primeiro.
fn spread(groups: &mut Vec<Group>, ids: &[u32]) {
    let mut free = ids.to_vec();
    for g in groups.iter_mut() {
        g.parts.retain(|id| free.iter().position(|f| f == id).map(|at| free.remove(at)).is_some());
    }
    if !free.is_empty() {
        if groups.is_empty() {
            groups.push(Group::default());
        }
        groups[0].parts.extend(free);
        groups[0].parts.sort_by_key(|id| ids.iter().position(|i| i == id));
    }
    groups.retain(|g| !g.parts.is_empty());
}

/// Quantos presets aparecem nos exemplos dos dois modos do carrossel.
const SAMPLES: usize = 5;

/// A volta do carrossel em que cai a vez `turn`: a ordem dela, e o lugar da vez nessa ordem.
fn lap_of(turn: u64, n: usize, shuffle: bool) -> (Vec<usize>, usize) {
    let (lap, at) = (turn / n as u64, (turn % n as u64) as usize);
    (if shuffle { shuffled(lap, n) } else { (0..n).collect() }, at)
}

/// Uma vez do exemplo do carrossel com `n` presets, pela regra de verdade: quem está aceso e quem já passou nesta volta.
pub fn example(turn: u64, n: usize, shuffle: bool) -> (usize, Vec<bool>) {
    // Um sorteio pode sair quase em ordem: o exemplo começa numa volta em que se vê a diferença.
    let clear = |lap: &u64| {
        let order = shuffled(*lap, n);
        order[0] != 0 && order.windows(2).all(|w| w[1] != w[0] + 1)
    };
    let first = if shuffle { (0..200).find(clear).unwrap_or(0) } else { 0 };
    let (order, at) = lap_of(first * n as u64 + turn, n, shuffle);
    (order[at], (0..n).map(|i| order[..at].contains(&i)).collect())
}

/// A ordem sorteada de uma volta do carrossel. O primeiro nunca repete o último da volta anterior.
fn shuffled(lap: u64, n: usize) -> Vec<usize> {
    let order = |lap: u64| {
        let mut list: Vec<usize> = (0..n).collect();
        let mut seed = lap.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5851_F42D_4C95_7F2D;
        for i in (1..n).rev() {
            seed = (seed ^ (seed >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ (seed >> 32);
            list.swap(i, (seed % (i as u64 + 1)) as usize);
        }
        list
    };
    // Com dois, sortear só faria um deles repetir.
    if n < 3 {
        return (0..n).collect();
    }
    let mut list = order(lap);
    if lap > 0 && order(lap - 1).last() == list.first() {
        // Troca com o segundo: o último da volta fica no lugar, e a conta da próxima continua valendo.
        list.swap(0, 1);
    }
    list
}

impl Config {
    /// Deixa a lista com as peças do gabinete de verdade. Quem vem de uma versão antiga mantém os efeitos: as peças novas entram
    /// no lugar das que havia no controlador.
    fn furnish(&mut self) {
        let done = self.parts.len() >= CASE.len() && self.parts.iter().zip(CASE).all(|(p, (kind, spot, _))| (p.kind, p.spot) == (kind, spot));
        if std::mem::replace(&mut self.layout, LAYOUT) == LAYOUT || done {
            return;
        }
        let old = std::mem::take(&mut self.parts);
        let wired: Vec<&Part> = old.iter().filter(|p| p.wired()).collect();
        let (leds, port) = wired.first().map_or((usual(Kind::Fan), Port::default()), |p| (p.leds, p.port));
        let first = old.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let fresh = CASE.iter().zip(first..).map(|((kind, spot, name), id)| Part { id, kind: *kind, name: (*name).into(), spot: *spot, port, first: 0, leds });
        self.parts = fresh.collect();
        let new: Vec<u32> = self.parts.iter().map(|p| p.id).collect();
        for groups in self.presets.iter_mut().map(|p| &mut p.groups).chain([&mut self.groups]) {
            if let Some(g) = groups.iter_mut().find(|g| g.parts.iter().any(|id| wired.iter().any(|p| p.id == *id))) {
                g.parts.extend(&new);
            }
        }
        self.parts.extend(old.into_iter().filter(|p| matches!(p.kind, Kind::Memory | Kind::Graphics)));
        self.mirrored = true;
        self.line_up();
    }

    /// Põe uma peça nova no fim, com o primeiro nome livre.
    pub fn add(&mut self, kind: Kind, spot: Spot) -> u32 {
        let id = self.parts.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let same = self.parts.iter().filter(|p| p.kind == kind).count();
        let base = match kind {
            Kind::Fan => "Ventoinha",
            Kind::Pump => "Bomba",
            Kind::Strip => "Faixa",
            Kind::Memory => "Memória",
            Kind::Board => "Placa-mãe",
            Kind::Graphics => "Placa de vídeo",
            Kind::Plain => "Fita de 12 V",
        };
        let taken = |name: &str| self.parts.iter().any(|p| p.name == name);
        let numbered = |n: usize| if n == 1 && !matches!(kind, Kind::Fan | Kind::Memory) { base.to_string() } else { format!("{base} {n}") };
        let name = (1..).map(numbered).find(|n| !taken(n)).unwrap_or_default();
        self.parts.push(Part { id, kind, name, spot, port: Port::default(), first: if kind == Kind::Memory { same as u16 } else { 0 }, leds: usual(kind) });
        self.line_up();
        id
    }

    pub fn remove(&mut self, id: u32) {
        self.parts.retain(|p| p.id != id);
        self.line_up();
        self.tidy();
    }

    /// Diz que há uma fita numa saída de 12 V, ou que não há mais. Devolve a peça nova.
    pub fn plug_plain(&mut self, outlet: u8, on: bool) -> Option<u32> {
        let here = |p: &Part| p.kind == Kind::Plain && p.first == u16::from(outlet);
        if !on {
            self.parts.retain(|p| !here(p));
        } else if let (Some((_, name)), false) = (PLAIN.iter().find(|(o, _)| *o == outlet), self.parts.iter().any(here)) {
            let id = self.add(Kind::Plain, Spot::default());
            if let Some(part) = self.parts.last_mut() {
                (part.name, part.first) = ((*name).into(), u16::from(outlet));
            }
            self.tidy();
            return Some(id);
        }
        self.tidy();
        None
    }

    /// Muda a ordem das cores nas saídas desta peça; sem ordem, volta a valer a do chip.
    pub fn set_order(&mut self, id: u32, order: Option<Order>) {
        for outlet in self.part(id).map(Part::outlets).unwrap_or_default() {
            match order {
                Some(order) => drop(self.orders.insert(outlet, order)),
                None => drop(self.orders.remove(&outlet)),
            }
        }
    }

    /// Guarda a cor nas favoritas, ou a tira de lá.
    pub fn favor(&mut self, color: Rgb) {
        if let Some(at) = self.favorites.iter().position(|c| *c == color) {
            self.favorites.remove(at);
        } else {
            self.favorites.insert(0, color);
            self.favorites.truncate(FAVORITES);
        }
    }

    /// As luzes ficam apagadas ao sair, porque o programa fechou ou porque o PC está desligando.
    pub fn ends_dark(&self, shutdown: bool) -> bool {
        self.dark_on_shutdown.filter(|_| shutdown).unwrap_or(self.dark_on_exit)
    }

    pub fn part(&self, id: u32) -> Option<&Part> {
        self.parts.iter().find(|p| p.id == id)
    }

    /// Um controlador que repete manda o mesmo desenho em todas as saídas: aí a quantidade de LEDs é uma só.
    pub fn set_mirrored(&mut self, on: bool) {
        self.mirrored = on;
        if !on {
            self.parts.iter_mut().filter(|p| p.wired()).for_each(|p| p.leds = usual(p.kind));
        }
        self.line_up();
        self.agree();
    }

    /// Quem mostra os mesmos LEDs só pode ter uma cena.
    fn agree(&mut self) {
        let wired: Vec<u32> = self.parts.iter().filter(|p| p.wired()).map(|p| p.id).collect();
        for id in wired {
            let bound = self.bound(&[id]);
            if bound.len() > 1 && self.split(&bound) > 1 {
                self.join(&bound);
            }
        }
    }

    /// Refaz a fila dos conectores: uma peça depois da outra, ou todas do começo quando elas se repetem.
    pub fn line_up(&mut self) {
        let same = self.parts.iter().find(|p| p.wired() && self.mirrored).map(|p| p.leds);
        let mut next = [0u16; 2];
        for p in self.parts.iter_mut().filter(|p| p.wired()) {
            p.leds = same.unwrap_or(p.leds);
            p.leds = p.leds.clamp(*LEDS.start(), *LEDS.end());
            let at = (0..2).filter(|s| p.port.covers(*s)).map(|s| next[s]).max().unwrap_or(0);
            p.first = if same.is_some() { 0 } else { at.min(LINE - p.leds) };
            for (s, next) in next.iter_mut().enumerate() {
                if p.port.covers(s) {
                    *next = at + p.leds;
                }
            }
        }
    }

    /// Põe uma peça noutro conector; o watercooler vai inteiro. Quem passa a dividir os LEDs com outros entra na cena deles.
    pub fn plug(&mut self, id: u32, port: Port) {
        let cooler = self.part(id).is_some_and(Part::cooler);
        for p in self.parts.iter_mut().filter(|p| p.id == id || cooler && p.cooler()) {
            p.port = port;
        }
        self.line_up();
        self.agree();
    }

    /// A cor de cada peça no teste da montagem. Com o controlador repetindo, a cor é do conector: olhando o gabinete dá para saber
    /// em qual ele está.
    pub fn mark(&self, part: &Part, strip: usize) -> Rgb {
        match part.kind {
            Kind::Memory => badge(2 + usize::from(part.first)),
            Kind::Graphics => badge(6),
            // Longe do vermelho e do azul, que são os dos conectores de fita.
            Kind::Plain => badge(PLAIN.iter().position(|(o, _)| u16::from(*o) == part.first).map_or(7, |at| [7, 5, 4][at])),
            _ if self.mirrored => badge(strip),
            _ => badge(self.parts.iter().position(|p| p.id == part.id).unwrap_or(0)),
        }
    }

    /// Quantos LEDs há num conector.
    pub fn line(&self, strip: usize) -> usize {
        self.parts.iter().filter(|p| p.wired() && p.port.covers(strip)).map(|p| p.range().end).max().unwrap_or(0).min(usize::from(LINE))
    }

    /// Cada peça em um grupo, e só um; grupo vazio some. Arquivo mexido à mão ou de outra versão sai daqui inteiro.
    pub fn tidy(&mut self) {
        let mut seen = Vec::new();
        self.parts.retain_mut(|p| {
            if p.kind != Kind::Plain {
                return true;
            }
            p.leds = 1;
            let real = PLAIN.iter().any(|(o, _)| u16::from(*o) == p.first) && !seen.contains(&p.first);
            seen.push(p.first);
            real
        });
        self.favorites.truncate(FAVORITES);
        let ids: Vec<u32> = self.parts.iter().map(|p| p.id).collect();
        if let Some(scene) = self.all.take() {
            self.groups = vec![Group { scene, ..Group::default() }];
        }
        self.own.iter_mut().for_each(Own::fit);
        spread(&mut self.groups, &ids);
        self.presets.iter_mut().for_each(|p| spread(&mut p.groups, &ids));
    }

    /// O preset da vez no carrossel, e há quantos segundos ele entrou.
    pub fn riding(&self, now: f64) -> Option<(usize, f64)> {
        let list: Vec<usize> = (0..self.presets.len()).filter(|i| self.presets[*i].rides).collect();
        if !self.carousel.on || list.is_empty() {
            return None;
        }
        let every = f64::from(self.carousel.every.max(5));
        let past = (now - self.carousel.since).max(0.0);
        let (turn, inside) = ((past / every) as u64, past % every);
        let (order, at) = lap_of(turn, list.len(), self.carousel.shuffle);
        Some((list[order[at]], inside))
    }

    /// Os presets dos exemplos do carrossel: os primeiros da roda. Com menos de três não se vê diferença entre os modos, e valem
    /// também os que estão fora dela ou, faltando ainda, os que já vêm prontos.
    pub fn samples(&self) -> Vec<Preset> {
        let mut list: Vec<Preset> = self.presets.iter().filter(|p| p.rides).take(SAMPLES).cloned().collect();
        if list.len() < 3 {
            list = self.presets.iter().take(SAMPLES).cloned().collect();
        }
        if list.len() < 3 {
            let ids: Vec<u32> = self.parts.iter().map(|p| p.id).collect();
            list = starters();
            list.truncate(SAMPLES);
            list.iter_mut().for_each(|p| spread(&mut p.groups, &ids));
        }
        list
    }

    /// Quanto falta para o carrossel trocar, em segundos.
    pub fn next_turn(&self, now: f64) -> Option<f64> {
        self.riding(now).map(|(_, inside)| f64::from(self.carousel.every.max(5)) - inside)
    }

    pub fn wear(&mut self, preset: usize) {
        if let Some(p) = self.presets.get(preset) {
            self.groups.clone_from(&p.groups);
        }
    }

    /// Guarda o que está nas luzes agora como um preset novo.
    pub fn keep(&mut self) -> usize {
        let name = (1..).map(|n| format!("Preset {n}")).find(|n| !self.presets.iter().any(|p| p.name == *n)).unwrap_or_default();
        self.presets.push(Preset { name, groups: self.groups.clone(), rides: true });
        self.presets.len() - 1
    }

    /// Liga o carrossel começando pelo preset em uso, se ele estiver na roda.
    pub fn ride(&mut self, on: bool, now: f64) {
        let list: Vec<&Preset> = self.presets.iter().filter(|p| p.rides).collect();
        let first = list.iter().position(|p| p.groups == self.groups).filter(|_| !self.carousel.shuffle).unwrap_or(0);
        self.carousel.since = now - first as f64 * f64::from(self.carousel.every.max(5));
        self.carousel.on = on && !list.is_empty();
    }

    pub fn group_of(&self, id: u32) -> Option<&Group> {
        self.groups.iter().find(|g| g.parts.contains(&id))
    }

    /// A lista com as peças que, por fiação, mostram o mesmo que alguma dela. Na ordem do gabinete.
    pub fn bound(&self, ids: &[u32]) -> Vec<u32> {
        let mut all: Vec<&Part> = self.parts.iter().filter(|p| ids.contains(&p.id)).collect();
        loop {
            let more: Vec<&Part> = self.parts.iter().filter(|p| !all.iter().any(|a| a.id == p.id) && all.iter().any(|a| a.mirrors(p))).collect();
            if more.is_empty() {
                break;
            }
            all.extend(more);
        }
        self.parts.iter().filter(|p| all.iter().any(|a| a.id == p.id)).map(|p| p.id).collect()
    }

    /// Quantos grupos diferentes há nestas peças: mais de um quer dizer que elas não estão sincronizadas.
    pub fn split(&self, ids: &[u32]) -> usize {
        self.groups.iter().filter(|g| g.parts.iter().any(|p| ids.contains(p))).count()
    }

    /// Junta exatamente estas peças num grupo, com a cena da primeira, e devolve o grupo para ajustar.
    pub fn join(&mut self, ids: &[u32]) -> Option<&mut Group> {
        let first = ids.iter().find_map(|id| self.group_of(*id))?.clone();
        if let Some(at) = self.groups.iter().position(|g| g.parts.len() == ids.len() && ids.iter().all(|id| g.parts.contains(id))) {
            return self.groups.get_mut(at);
        }
        for g in &mut self.groups {
            g.parts.retain(|id| !ids.contains(id));
        }
        self.groups.retain(|g| !g.parts.is_empty());
        self.groups.push(Group { parts: self.parts.iter().map(|p| p.id).filter(|id| ids.contains(id)).collect(), ..first });
        self.groups.last_mut()
    }

    /// Deixa as peças de um tipo iguais ao que o motor encontrou: os LEDs de cada uma, na ordem.
    fn found(&mut self, kind: Kind, leds: &[u8]) {
        while self.parts.iter().filter(|p| p.kind == kind).count() < leds.len() {
            self.add(kind, Spot::default());
        }
        let mut at = 0;
        self.parts.retain_mut(|p| {
            if p.kind != kind {
                return true;
            }
            at += 1;
            p.first = at as u16 - 1;
            leds.get(at - 1).inspect(|l| p.leds = u16::from(**l)).is_some()
        });
    }

    /// Acerta a memória e a placa de vídeo pelo estado do motor. O que ele não achou fica como está: pode ser só demora.
    pub fn match_state(&mut self, state: &State) -> bool {
        let before = self.parts.clone();
        if !state.sticks.is_empty() {
            self.found(Kind::Memory, &state.sticks);
        }
        if state.graphics > 0 {
            self.found(Kind::Graphics, &[state.graphics]);
        }
        self.tidy();
        self.parts != before
    }

    /// Calcula as luzes de todas as peças no instante `now`, sem o brilho geral. É a mesma conta na janela e no motor.
    pub fn play(&self, now: f64, live: &Live, each: impl FnMut(&Part, &[Color])) {
        self.play_groups(&self.groups, now, live, each);
    }

    /// O mesmo, passando aos poucos do que havia antes: `k` vai de 0 (só o antigo) a 1.
    pub fn play_from(&self, old: &[Group], k: f32, now: f64, live: &Live, each: impl FnMut(&Part, &[Color])) {
        self.play_between(old, &self.groups, k, now, live, each);
    }

    /// O mesmo, entre duas aparências quaisquer.
    pub fn play_between(&self, old: &[Group], new: &[Group], k: f32, now: f64, live: &Live, mut each: impl FnMut(&Part, &[Color])) {
        let mut before: Vec<(u32, Vec<Color>)> = Vec::new();
        self.play_groups(old, now, live, |p, leds| before.push((p.id, leds.to_vec())));
        self.play_groups(new, now, live, |p, leds| {
            let old = before.iter().find(|(id, _)| *id == p.id).map(|(_, l)| l.as_slice()).unwrap_or_default();
            let mixed: Vec<Color> = leds.iter().enumerate().map(|(i, c)| mix(old.get(i).copied().unwrap_or(BLACK), *c, k)).collect();
            each(p, &mixed);
        });
    }

    /// Onde começa o pedaço de cada peça do grupo, e quantos LEDs o desenho inteiro tem. Peças que repetem os LEDs uma da outra
    /// dividem o mesmo pedaço; sem percurso, todas começam do zero e vale a mais comprida.
    fn places(&self, g: &Group) -> (Vec<(&Part, usize)>, usize) {
        let mut places: Vec<(&Part, usize)> = Vec::new();
        let (mut total, mut longest) = (0, 0);
        for p in self.parts.iter().filter(|p| g.parts.contains(&p.id)) {
            let twin = places.iter().find(|(q, _)| q.mirrors(p) && q.leds == p.leds).map(|(_, at)| *at);
            places.push((p, if g.across { twin.unwrap_or(total) } else { 0 }));
            total += if twin.is_none() { p.count() } else { 0 };
            longest = longest.max(p.count());
        }
        (places, if g.across { total } else { longest })
    }

    /// Quantos LEDs o desenho deste grupo tem, e quantos há em cada peça, se for a mesma quantidade em todas.
    pub fn lamps(&self, g: &Group) -> (usize, Option<usize>) {
        let (places, total) = self.places(g);
        let first = places.first().map(|(p, _)| p.count());
        (total, first.filter(|n| places.iter().all(|(p, _)| p.count() == *n)))
    }

    /// As luzes de um preset, sem vesti-lo.
    pub fn play_groups(&self, groups: &[Group], now: f64, live: &Live, mut each: impl FnMut(&Part, &[Color])) {
        let mut leds = Vec::new();
        for g in groups {
            let (tune, seconds) = (g.scene.tune(), now - g.since);
            let (places, total) = self.places(g);
            for (i, (p, at)) in places.iter().enumerate() {
                if i == 0 || !g.across {
                    leds.clear();
                    leds.resize(if g.across { total } else { p.count() }, BLACK);
                    match g.scene.own.and_then(|id| self.own(id)) {
                        Some(own) => own.render(seconds, live, &mut leds),
                        None => g.scene.effect.render(&tune, seconds, live, &mut leds),
                    }
                    let force = g.force();
                    if force < 1.0 {
                        leds.iter_mut().for_each(|c| *c = scale(*c, force));
                    }
                }
                each(p, &leds[*at..at + p.count()]);
            }
        }
    }

    pub fn animated(&self) -> bool {
        self.on && self.groups.iter().any(|g| !g.off && (g.scene.own.is_some() || g.scene.effect.traits().animated))
    }

    /// Alguma luz acompanha o som.
    pub fn listens(&self) -> bool {
        self.uses(Effect::hears) || self.groups.iter().any(|g| g.scene.own.and_then(|id| self.own(id)).is_some_and(Own::hears))
    }

    pub fn own(&self, id: u32) -> Option<&Own> {
        self.own.iter().find(|o| o.id == id)
    }

    /// Um efeito novo, igual ao `from` ou do zero, com um nome livre.
    pub fn invent(&mut self, from: Option<u32>) -> u32 {
        let id = self.own.iter().map(|o| o.id).max().unwrap_or(0) + 1;
        let base = from.and_then(|id| self.own(id)).cloned();
        let name = (1..).map(|n| format!("Meu efeito {n}")).find(|n| !self.own.iter().any(|o| o.name == *n)).unwrap_or_default();
        let mut own = Own { id, name, layers: base.map(|b| b.layers).unwrap_or_default() };
        own.fit();
        self.own.push(own);
        id
    }

    /// Apaga um efeito montado. Quem o usava volta ao efeito pronto que tinha antes.
    pub fn forget(&mut self, id: u32) {
        self.own.retain(|o| o.id != id);
        let all = self.presets.iter_mut().flat_map(|p| &mut p.groups).chain(&mut self.groups);
        all.filter(|g| g.scene.own == Some(id)).for_each(|g| g.scene.own = None);
    }

    /// O brilho geral agora, de 0 a 1, já com o descanso da noite.
    pub fn glow(&self, hour: u8) -> f32 {
        let night = if self.night.covers(hour) { f32::from(self.night.level.min(100)) / 100.0 } else { 1.0 };
        if self.on { f32::from(self.brightness.min(100)) / 100.0 * night } else { 0.0 }
    }

    pub fn uses(&self, effect: impl Fn(Effect) -> bool) -> bool {
        self.groups.iter().any(|g| g.scene.own.is_none() && effect(g.scene.effect))
    }

    pub fn may_announce(&self, version: &str, now: u64) -> bool {
        self.snooze.version != version || now >= self.snooze.until
    }

    pub fn announce_later(&mut self, version: &str, now: u64) {
        self.snooze = Snooze { version: version.into(), until: now + crate::release::LATER };
    }

    pub fn folder() -> PathBuf {
        std::env::var_os("KAGE_RGB_HOME").map_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Kage RGB"), PathBuf::from)
    }

    pub fn path() -> PathBuf {
        Config::folder().join("config.json")
    }

    /// Sem arquivo, vale o de fábrica. Quem lê costuma gravar depois: por isso, com o arquivo preso por um instante (o antivírus,
    /// uma cópia), espera em vez de seguir com o de fábrica; e o estragado fica guardado ao lado.
    pub fn load(path: &Path) -> Config {
        for _ in 0..20 {
            if let Some(config) = Config::read(path) {
                return config;
            }
            if !path.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        let _ = std::fs::copy(path, path.with_extension("json.estragado"));
        Config::default()
    }

    /// O que está gravado; `None` se não há arquivo ou se não dá para lê-lo agora.
    pub fn read(path: &Path) -> Option<Config> {
        let mut c: Config = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
        // Dois pedaços com o mesmo número não teriam como ser separados.
        let mut seen = Vec::new();
        c.parts.retain(|p| !seen.contains(&p.id) && { seen.push(p.id); true });
        // Quem já tinha escolhido continua com as mesmas cores, mesmo que o Windows esteja no outro modo.
        if let Some(dark) = c.dark.take() {
            c.theme = if dark { ThemeChoice::Dark } else { ThemeChoice::Light };
        }
        c.furnish();
        c.line_up();
        c.tidy();
        Some(c)
    }

    /// Grava ao lado e troca de lugar: o motor nunca lê um arquivo pela metade.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let draft = path.with_extension("json.novo");
        std::fs::write(&draft, serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?)?;
        std::fs::rename(&draft, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("kage-rgb-{}-{name}.json", std::process::id()))
    }

    fn ids(c: &Config, kind: Kind) -> Vec<u32> {
        c.parts.iter().filter(|p| p.kind == kind).map(|p| p.id).collect()
    }

    /// Cada peça com os LEDs dela, como num controlador que não repete.
    fn apart() -> Config {
        let mut c = Config::default();
        c.set_mirrored(false);
        c
    }

    #[test]
    fn arquivo_estragado_ou_ausente_nao_apaga_o_que_a_pessoa_tinha() {
        let path = place("estragado");
        assert_eq!((Config::read(&path), Config::load(&path)), (None, Config::default()));
        std::fs::write(&path, r#"{"presets":[{"name":"Meu"#).unwrap();
        assert_eq!((Config::read(&path), Config::load(&path)), (None, Config::default()));
        let kept = path.with_extension("json.estragado");
        assert!(std::fs::read_to_string(&kept).unwrap().contains("Meu"));
        // Preso só por um instante: espera e lê o certo.
        let mine = Config { brightness: 33, ..Config::default() };
        let (late, wanted) = (path.clone(), mine.clone());
        let writer = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(120));
            wanted.save(&late).unwrap();
        });
        assert_eq!(Config::load(&path), mine);
        writer.join().unwrap();
        for file in [path, kept] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn depois_vale_so_para_aquela_versao_e_por_tres_dias() {
        let mut c = Config::default();
        assert!(c.may_announce("0.9.1", 1_000));
        c.announce_later("0.9.1", 1_000);
        assert!(!c.may_announce("0.9.1", 1_000 + crate::release::LATER - 1));
        assert!(c.may_announce("0.9.1", 1_000 + crate::release::LATER) && c.may_announce("0.9.2", 1_001));
        // Quem vem de uma versão sem isto começa procurando.
        assert!(serde_json::from_str::<Config>("{}").unwrap().check_updates);
    }

    #[test]
    fn quem_vem_da_versao_anterior_ganha_as_pecas_novas_e_mantem_os_efeitos() {
        let path = place("layout");
        let part = |id: u32, kind: &str, spot: &str, leds: u16| format!(r#"{{"id":{id},"kind":"{kind}","name":"x","spot":"{spot}","port":"first","leds":{leds}}}"#);
        let parts = [part(1, "fan", "top", 9), part(2, "fan", "front", 9), part(3, "board", "front", 1), part(4, "memory", "front", 8), part(5, "graphics", "front", 3)].join(",");
        let groups = r#"[{"scene":{"effect":"fire"},"parts":[1,2,3]},{"scene":{"effect":"comet"},"parts":[4,5]}]"#;
        std::fs::write(&path, format!(r#"{{"parts":[{parts}],"mirrored":false,"groups":{groups},"presets":[{{"name":"A","groups":{groups},"rides":true}}]}}"#)).unwrap();
        let c = Config::load(&path);
        assert_eq!((c.mirrored, ids(&c, Kind::Fan).len(), ids(&c, Kind::Board).len(), c.parts.len()), (true, 11, 0, 15));
        assert!(c.parts.iter().filter(|p| p.wired()).all(|p| (p.leds, p.port) == (9, Port::First)));
        for groups in [&c.groups, &c.presets[0].groups] {
            assert_eq!(groups.iter().map(|g| (g.scene.effect, g.parts.len())).collect::<Vec<_>>(), [(Effect::Fire, 13), (Effect::Comet, 2)]);
        }
        // Uma vez só: a segunda leitura não mexe em nada.
        c.save(&path).unwrap();
        assert_eq!(Config::load(&path), c);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn o_watercooler_muda_de_conector_inteiro_e_ganha_cena_propria() {
        let mut c = Config::default();
        let (fans, pump) = (ids(&c, Kind::Fan), ids(&c, Kind::Pump)[0]);
        c.parts.iter().map(|p| p.id).collect::<Vec<_>>().into_iter().for_each(|id| c.plug(id, Port::First));
        c.plug(pump, Port::Second);
        assert_eq!(c.bound(&[pump]).len(), 4);
        assert_eq!(c.bound(&fans[..1]).len(), 9);
        let cooler = c.bound(&[pump]);
        c.join(&cooler).unwrap().scene.effect = Effect::Fire;
        assert_eq!(c.groups.len(), 2);
        // De volta ao mesmo conector, a luz volta a ser uma só.
        c.plug(pump, Port::First);
        assert_eq!((c.bound(&[pump]).len(), c.groups.len()), (13, 1));
        let part = c.part(pump).unwrap();
        assert_eq!((c.mark(part, 0), c.mark(part, 1)), (badge(0), badge(1)));
    }

    #[test]
    fn um_grupo_apagado_ou_fraco_nao_mexe_nos_outros() {
        let mut c = Config::default();
        c.match_state(&State { graphics: 3, ..sticks(&[8]) });
        let (card, stick) = (ids(&c, Kind::Graphics)[0], ids(&c, Kind::Memory)[0]);
        c.groups[0].scene.effect = Effect::Static;
        c.join(&[card]).unwrap().off = true;
        c.join(&[stick]).unwrap().level = 50;
        let mut seen = BTreeMap::new();
        c.play(1.0, &Live::default(), |p, l| { seen.insert(p.id, l[0]); });
        let whole = seen[&c.parts[0].id];
        assert!(whole[1] > 0.5 && seen[&card] == BLACK && (seen[&stick][1] - whole[1] / 2.0).abs() < 1e-4);
        c.groups.iter_mut().for_each(|g| g.off = true);
        c.groups[0].scene.effect = Effect::Fire;
        assert!(!c.animated());
    }

    #[test]
    fn a_saida_de_12_v_entra_e_sai_com_a_cena_dela() {
        let mut c = Config::default();
        let before = c.clone();
        assert_eq!(c.plug_plain(7, true), None);
        assert_eq!(c, before);
        let id = c.plug_plain(4, true).unwrap();
        assert_eq!(c.plug_plain(4, true), None, "a mesma saída não entra duas vezes");
        let part = c.part(id).unwrap().clone();
        assert_eq!((part.name.as_str(), part.leds, part.outlets(), part.wired()), ("LED_C2", 1, vec![4], false));
        assert_eq!(c.bound(&[id]), [id]);
        c.join(&[id]).unwrap().scene.effect = Effect::Breathing;
        let mut seen = 0;
        c.play(1.0, &Live::default(), |p, l| if p.id == id { seen = l.len() });
        assert_eq!((seen, c.groups.len()), (1, 2));
        // Duas de uma vez, na mesma saída, só por arquivo mexido à mão.
        c.parts.push(Part { id: 999, ..part });
        c.tidy();
        assert!(c.part(999).is_none());
        c.plug_plain(4, false);
        assert_eq!((c.parts.len(), c.groups.len()), (before.parts.len(), 1));
    }

    #[test]
    fn a_pintura_tem_um_led_para_cada_lugar() {
        let mut c = Config::default();
        c.match_state(&sticks(&[8, 8, 8, 8]));
        let memory = ids(&c, Kind::Memory);
        let g = c.join(&memory).unwrap().clone();
        assert_eq!(c.lamps(&g), (8, Some(8)));
        assert_eq!(c.lamps(&Group { across: true, ..g }), (32, Some(8)));
        // As treze peças do conector que repete valem por uma.
        let all = Group { across: true, parts: c.parts.iter().map(|p| p.id).collect(), ..Group::default() };
        assert_eq!(c.lamps(&all), (40, Some(8)));
        c.match_state(&State { graphics: 3, ..sticks(&[8, 8, 8, 8]) });
        let all = Group { parts: c.parts.iter().map(|p| p.id).collect(), ..all };
        assert_eq!((c.lamps(&all), c.lamps(&Group { across: false, ..all.clone() })), ((43, None), (8, None)));
    }

    #[test]
    fn a_ordem_das_cores_vale_para_as_saidas_da_peca() {
        let mut c = Config::default();
        let (fan, order) = (ids(&c, Kind::Fan)[0], Order::seen(1, 0));
        c.set_order(fan, order);
        assert_eq!(c.orders.keys().copied().collect::<Vec<_>>(), STRIPS);
        c.plug(fan, Port::First);
        c.set_order(fan, None);
        assert_eq!(c.orders.keys().copied().collect::<Vec<_>>(), [STRIPS[1]]);
        let path = place("ordem");
        c.save(&path).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains(r#""6": "GRB""#));
        assert_eq!(Config::load(&path), c);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn as_favoritas_entram_na_frente_e_saem_no_segundo_toque() {
        let mut c = Config::default();
        (0..20).for_each(|i| c.favor(Rgb(i, 0, 0)));
        assert_eq!((c.favorites.len(), c.favorites[0]), (FAVORITES, Rgb(19, 0, 0)));
        c.favor(Rgb(19, 0, 0));
        assert_eq!(c.favorites[0], Rgb(18, 0, 0));
    }

    #[test]
    fn ao_desligar_vale_o_de_fechar_ate_a_pessoa_escolher() {
        let mut c = Config { dark_on_exit: true, ..Config::default() };
        assert_eq!((c.ends_dark(false), c.ends_dark(true)), (true, true));
        c.dark_on_shutdown = Some(false);
        assert_eq!((c.ends_dark(false), c.ends_dark(true)), (true, false));
    }

    #[test]
    fn a_noite_passa_pela_meia_noite() {
        let mut c = Config { brightness: 80, ..Config::default() };
        assert_eq!(c.glow(23), 0.8);
        c.night = Night { on: true, from: 22, to: 7, level: 50 };
        assert_eq!([21, 22, 0, 6, 7].map(|h| c.glow(h)), [0.8, 0.4, 0.4, 0.4, 0.8]);
        c.night = Night { from: 13, to: 15, level: 0, ..c.night };
        assert_eq!([12, 13, 14, 15].map(|h| c.glow(h)), [0.8, 0.0, 0.0, 0.8]);
        c.on = false;
        assert_eq!(c.glow(12), 0.0);
    }

    #[test]
    fn o_efeito_montado_toca_e_quem_o_usava_sobrevive_a_ele() {
        let mut c = Config::default();
        let id = c.invent(None);
        c.own.last_mut().unwrap().layers[0] = own::Layer { shape: own::Shape::Solid, tune: Tune { colors: vec![Rgb(0, 255, 0)], ..Tune::default() }, ..own::Layer::default() };
        c.groups[0].scene.own = Some(id);
        let at = c.keep();
        let first = |c: &Config| { let mut out = Vec::new(); c.play(1.0, &Live::default(), |_, l| out.push(l[0])); out[0] };
        assert_eq!(first(&c), [0.0, 1.0, 0.0]);
        assert_eq!(c.invent(Some(id)), id + 1);
        assert_eq!(c.own[c.own.len() - 1].layers, c.own(id).unwrap().layers);
        c.forget(id);
        assert!(c.own(id).is_none() && c.groups[0].scene.own.is_none() && c.presets[at].groups[0].scene.own.is_none());
        assert_ne!(first(&c), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn a_configuracao_vai_e_volta_do_disco() {
        let path = place("volta");
        let mut c = Config { brightness: 35, ..apart() };
        c.match_state(&sticks(&[8, 8]));
        let fans = ids(&c, Kind::Fan);
        let g = c.join(&fans[..2]).unwrap();
        g.scene.effect = Effect::Fire;
        g.scene.set_tune(Tune { speed: 80, ..Effect::Fire.default_tune() });
        g.across = true;
        c.save(&path).unwrap();
        assert_eq!(Config::load(&path), c);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn arquivo_estragado_ou_incompleto_nao_derruba() {
        let path = place("ruim");
        for text in ["", "{", "[]", r#"{"groups":[{"scene":{"effect":"nao-existe"}}]}"#, r#"{"parts":[{"id":1}]}"#] {
            std::fs::write(&path, text).unwrap();
            assert_eq!(Config::load(&path), Config::default(), "{text}");
        }
        std::fs::write(&path, r#"{"brightness":10,"groups":[{"parts":[1,1,99]},{"parts":[1]},{"parts":[]}]}"#).unwrap();
        let c = Config::load(&path);
        assert_eq!((c.brightness, c.groups.len()), (10, 1));
        assert_eq!(c.groups[0].parts.len(), c.parts.len());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn quem_so_tinha_claro_ou_escuro_continua_com_as_mesmas_cores() {
        let path = place("tema");
        for (old, theme) in [("true", ThemeChoice::Dark), ("false", ThemeChoice::Light)] {
            std::fs::write(&path, format!(r#"{{"brightness":60,"dark":{old}}}"#)).unwrap();
            let c = Config::load(&path);
            assert_eq!((c.theme, c.brightness), (theme, 60));
            // O campo antigo some do arquivo e não volta a mandar.
            c.save(&path).unwrap();
            assert!(!std::fs::read_to_string(&path).unwrap().contains("\"dark\":"));
            Config { theme: ThemeChoice::System, ..c }.save(&path).unwrap();
            assert_eq!(Config::load(&path).theme, ThemeChoice::System);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_cena_da_versao_anterior_continua() {
        let path = place("antiga");
        std::fs::write(&path, r##"{"on":true,"brightness":60,"together":true,"all":{"effect":"gradient","tunes":{"gradient":{"colors":["#010203","#040506"],"speed":70}}},"leds":[60,60]}"##).unwrap();
        let c = Config::load(&path);
        assert_eq!((c.brightness, c.groups.len(), c.groups[0].scene.effect), (60, 1, Effect::Gradient));
        assert_eq!(c.groups[0].scene.tune().colors, [Rgb(1, 2, 3), Rgb(4, 5, 6)]);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn juntar_e_separar_pecas() {
        let mut c = apart();
        let fans = ids(&c, Kind::Fan);
        c.join(&fans[..3]).unwrap().scene.effect = Effect::Fire;
        c.join(&fans[2..4]).unwrap().scene.effect = Effect::Comet;
        let effect = |c: &Config, id: u32| c.group_of(id).unwrap().scene.effect;
        assert_eq!(effect(&c, fans[1]), Effect::Fire);
        assert_eq!(effect(&c, fans[2]), Effect::Comet);
        assert_eq!(effect(&c, fans[7]), Effect::Rainbow);
        assert_eq!((c.split(&fans), c.groups.len()), (3, 3));
        // Tudo junto de novo: um grupo só, com a cena da primeira.
        let all: Vec<u32> = c.parts.iter().map(|p| p.id).collect();
        c.join(&all).unwrap();
        assert_eq!((c.groups.len(), effect(&c, fans[7])), (1, Effect::Fire));
        assert!(c.join(&[]).is_none() && c.join(&[999]).is_none());
    }

    #[test]
    fn em_sequencia_cada_peca_tem_os_seus_leds_e_no_espelho_todas_andam_juntas() {
        let mut c = apart();
        let fans = ids(&c, Kind::Fan);
        assert_eq!(c.bound(&fans[..1]), [fans[0]]);
        assert_eq!(c.line(0), 11 * 8 + 12 + 20);
        c.set_mirrored(true);
        assert_eq!(c.bound(&fans[..1]).len(), 13);
        assert_eq!(c.line(1), 8);
        c.set_mirrored(false);
        assert_eq!(c.line(1), 11 * 8 + 12 + 20);
        // Em conectores diferentes, uma não puxa a outra.
        c.parts.iter_mut().for_each(|p| p.port = if p.id == fans[0] { Port::Second } else { Port::First });
        c.line_up();
        assert_eq!(c.bound(&fans[..1]), [fans[0]]);
    }

    #[test]
    fn mudar_a_velocidade_nao_faz_a_animacao_pular() {
        let mut c = Config::default();
        let look = |c: &Config, at: f64| {
            let mut out = Vec::new();
            c.play(at, &Live::default(), |_, l| out.extend_from_slice(l));
            out
        };
        let at = 1.8e9;
        let before = look(&c, at);
        c.groups[0].set_speed(90, at);
        for (a, b) in before.iter().flatten().zip(look(&c, at).iter().flatten()) {
            assert!((a - b).abs() < 0.01);
        }
    }

    fn sticks(leds: &[u8]) -> State {
        State { sticks: leds.to_vec(), ..State::default() }
    }

    #[test]
    fn a_memoria_e_a_placa_de_video_acompanham_o_que_o_motor_achou() {
        let mut c = Config::default();
        let before = c.parts.len();
        assert!(!c.match_state(&State::default()));
        assert!(c.match_state(&sticks(&[8, 8, 8, 8])));
        assert!(!c.match_state(&sticks(&[8, 8, 8, 8])));
        assert_eq!(c.parts.len(), before + 4);
        assert!(c.match_state(&State { graphics: 3, ..sticks(&[8, 8, 8, 8]) }));
        assert_eq!(c.parts.last().map(|p| (p.kind, p.leds)), Some((Kind::Graphics, 3)));
        assert_eq!(c.groups.iter().map(|g| g.parts.len()).sum::<usize>(), c.parts.len());
        // Os presets também ganham a peça nova.
        assert!(c.presets.iter().all(|p| p.groups.iter().map(|g| g.parts.len()).sum::<usize>() == c.parts.len()));
        assert!(c.match_state(&sticks(&[5])));
        assert_eq!(c.parts.iter().filter(|p| p.kind == Kind::Memory).map(|p| p.leds).collect::<Vec<_>>(), [5]);
    }

    #[test]
    fn o_preset_guarda_e_devolve_a_aparencia() {
        let mut c = apart();
        let fans = ids(&c, Kind::Fan);
        c.join(&fans).unwrap().scene.effect = Effect::Comet;
        let look = c.groups.clone();
        let at = c.keep();
        assert_eq!((c.presets[at].name.as_str(), c.presets[at].rides), ("Preset 1", true));
        c.wear(0);
        assert_eq!(c.groups.len(), 1);
        c.wear(at);
        assert_eq!(c.groups, look);
        assert_eq!(c.keep(), at + 1);
        assert_eq!(c.presets[at + 1].name, "Preset 2");
        c.wear(999);
        assert_eq!(c.groups, look);
    }

    #[test]
    fn o_carrossel_passa_por_todos_na_ordem_e_pula_quem_esta_fora() {
        let mut c = Config::default();
        assert_eq!(c.riding(1e9), None);
        c.presets[2].rides = false;
        c.carousel.every = 10;
        c.wear(1);
        c.ride(true, 1000.0);
        let seen: Vec<usize> = (0..6).map(|i| c.riding(1000.0 + f64::from(i) * 10.0 + 1.0).unwrap().0).collect();
        assert_eq!(seen, [1, 3, 4, 5, 0, 1]);
        assert!((c.next_turn(1003.0).unwrap() - 7.0).abs() < 1e-6);
        c.presets.iter_mut().for_each(|p| p.rides = false);
        assert_eq!(c.riding(1000.0), None);
        c.ride(true, 1000.0);
        assert!(!c.carousel.on);
    }

    #[test]
    fn sorteado_cada_volta_mostra_todos_sem_repetir_em_seguida() {
        let mut c = Config::default();
        c.carousel = Carousel { on: true, every: 10, shuffle: true, since: 0.0 };
        let n = c.presets.len();
        let seen: Vec<usize> = (0..n * 40).map(|i| c.riding(i as f64 * 10.0 + 1.0).unwrap().0).collect();
        assert!(seen.windows(2).all(|w| w[0] != w[1]));
        for lap in seen.chunks(n) {
            let mut all = lap.to_vec();
            all.sort_unstable();
            assert_eq!(all, (0..n).collect::<Vec<_>>());
        }
        assert!(seen.chunks(n).any(|lap| lap != &seen[..n]));
    }

    #[test]
    fn o_exemplo_do_carrossel_segue_a_regra_de_verdade() {
        let order = |n: usize, shuffle: bool| (0..n as u64 * 4).map(|turn| example(turn, n, shuffle).0).collect::<Vec<_>>();
        assert_eq!(order(3, false), [0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2]);
        assert_eq!(example(2, 3, false), (2, vec![true, true, false]));
        for n in 3..=SAMPLES {
            let seen = order(n, true);
            assert!(seen[0] != 0 && seen[..n].windows(2).all(|w| w[1] != w[0] + 1), "a primeira volta já parece sorteada: {seen:?}");
            assert!(seen.windows(2).all(|w| w[0] != w[1]), "{seen:?}");
            for (turn, at) in seen.iter().enumerate() {
                let (_, passed) = example(turn as u64, n, true);
                assert_eq!((passed.iter().filter(|p| **p).count(), passed[*at]), (turn % n, false));
            }
        }
    }

    #[test]
    fn os_exemplos_usam_os_presets_da_roda_e_nunca_faltam() {
        let names = |c: &Config| c.samples().into_iter().map(|p| p.name).collect::<Vec<_>>();
        let mut c = Config::default();
        c.presets[1].rides = false;
        let wanted: Vec<String> = c.presets.iter().filter(|p| p.rides).take(SAMPLES).map(|p| p.name.clone()).collect();
        assert_eq!(names(&c), wanted);
        c.presets.iter_mut().skip(2).for_each(|p| p.rides = false);
        assert_eq!(names(&c), c.presets.iter().take(SAMPLES).map(|p| p.name.clone()).collect::<Vec<_>>());
        c.presets.clear();
        let ready = c.samples();
        assert_eq!(ready.len(), SAMPLES);
        assert!(ready.iter().all(|p| p.groups.iter().map(|g| g.parts.len()).sum::<usize>() == c.parts.len()), "todas as peças acendem");
    }

    #[test]
    fn a_passagem_comeca_no_antigo_e_termina_no_novo() {
        let mut c = Config::default();
        let old = c.groups.clone();
        c.wear(1);
        let all = |c: &Config, k: Option<f32>| {
            let mut out = Vec::new();
            match k {
                Some(k) => c.play_from(&old, k, 5.0, &Live::default(), |_, l| out.extend_from_slice(l)),
                None => c.play(5.0, &Live::default(), |_, l| out.extend_from_slice(l)),
            }
            out
        };
        let close = |a: Vec<Color>, b: Vec<Color>| a.len() == b.len() && a.iter().flatten().zip(b.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-5);
        assert!(close(all(&c, Some(1.0)), all(&c, None)));
        let mut before = c.clone();
        before.groups = old.clone();
        assert!(close(all(&c, Some(0.0)), all(&before, None)));
        assert!(!close(all(&c, Some(0.5)), all(&c, None)));
    }

    #[test]
    fn passando_pelas_pecas_o_efeito_e_um_so() {
        let mut c = apart();
        c.groups[0].across = true;
        let (mut joined, mut whole) = (Vec::new(), vec![BLACK; c.parts.iter().map(|p| usize::from(p.leds)).sum()]);
        c.play(2.0, &Live::default(), |_, leds| joined.extend_from_slice(leds));
        Effect::Rainbow.render(&Effect::Rainbow.default_tune(), 2.0, &Live::default(), &mut whole);
        assert_eq!(joined, whole);
        // No espelho, as treze peças do conector dividem o mesmo pedaço.
        c.set_mirrored(true);
        let mut seen = Vec::new();
        c.play(2.0, &Live::default(), |p, leds| if p.kind == Kind::Fan { seen.push(leds.to_vec()) });
        assert!(seen.iter().all(|f| f == &seen[0]));
        c.groups[0].across = false;
        let mut first = Vec::new();
        c.play(2.0, &Live::default(), |p, leds| if p.kind == Kind::Fan { first.push(leds.to_vec()) });
        assert!(first.len() == 11 && first.iter().all(|f| f == &first[0]));
    }
}
