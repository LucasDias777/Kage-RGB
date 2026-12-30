//! Os efeitos. Cada um é uma conta do instante e da posição do LED, sem guardar nada: a janela e o motor desenham exatamente a mesma coisa.

use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

use crate::color::{BLACK, Color, Rgb, add, hsv, mix, scale};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effect {
    Static,
    Breathing,
    Cycle,
    Rainbow,
    Gradient,
    Wave,
    Comet,
    Scanner,
    Ripple,
    Rain,
    Stack,
    Twinkle,
    Confetti,
    Fire,
    Aurora,
    Plasma,
    Heartbeat,
    RainbowBreathing,
    Flash,
    DoubleFlash,
    Lightning,
    Random,
    StillRainbow,
    ColdRainbow,
    Blocks,
    RainbowComet,
    TwinComet,
    ShootingStar,
    Yoyo,
    Chase,
    Snake,
    Fill,
    Explode,
    Gather,
    Shake,
    Radiate,
    Claws,
    SoundLevel,
    SoundPulse,
    SoundWave,
    Processor,
    Graphics,
    Tour,
    Siren,
    Candle,
    Lava,
    Tide,
    Code,
    Neon,
    Balls,
    Pendulum,
    Helix,
    Kaleidoscope,
    Radar,
    Dawn,
    Chess,
    Paint,
    GraphicsLoad,
}

/// Como a janela separa os efeitos.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    Simple,
    Motion,
    Ambient,
    Reactive,
}

impl Family {
    pub const ALL: [(Family, &str); 4] =
        [(Family::Simple, "Simples"), (Family::Motion, "Movimento"), (Family::Ambient, "Ambiente"), (Family::Reactive, "Som e sensores")];
}

/// O que o PC está fazendo agora, para os efeitos que reagem a isso.
#[derive(Clone, PartialEq, Debug)]
pub struct Live {
    /// O volume do som, de 0 a 1, do instante de agora para trás.
    pub sound: [f32; Live::PAST],
    /// Uso do processador, de 0 a 1.
    pub processor: f32,
    /// Temperatura da placa de vídeo, em graus.
    pub graphics: f32,
    /// Uso da placa de vídeo, de 0 a 1.
    pub graphics_load: f32,
}

impl Live {
    pub const PAST: usize = 48;
}

impl Default for Live {
    fn default() -> Live {
        Live { sound: [0.0; Live::PAST], processor: 0.0, graphics: 30.0, graphics_load: 0.0 }
    }
}

/// Quantos LEDs cabem numa pintura.
pub const CANVAS: usize = 240;

/// O que dá para ajustar em cada efeito.
pub struct Traits {
    pub name: &'static str,
    /// Quantas cores ele aceita, do mínimo ao máximo. (0, 0): as cores são dele.
    pub colors: (usize, usize),
    pub animated: bool,
    pub direction: bool,
    /// O nome do segundo ajuste, quando existe.
    pub size: Option<&'static str>,
}

/// Os ajustes de um efeito.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Tune {
    pub colors: Vec<Rgb>,
    /// 0 a 100; 50 é o ritmo normal.
    pub speed: u8,
    /// 0 a 100: a cauda do cometa, a largura da onda, a quantidade de gotas.
    pub size: u8,
    pub reverse: bool,
}

impl Default for Tune {
    fn default() -> Tune {
        Tune { colors: Vec::new(), speed: 50, size: 50, reverse: false }
    }
}

impl Effect {
    /// Na ordem da tela.
    pub const ALL: [Effect; 58] = [
        Effect::Static,
        Effect::Paint,
        Effect::Breathing,
        Effect::RainbowBreathing,
        Effect::Heartbeat,
        Effect::Flash,
        Effect::DoubleFlash,
        Effect::Cycle,
        Effect::Random,
        Effect::Neon,
        Effect::StillRainbow,
        Effect::Tour,
        Effect::Rainbow,
        Effect::ColdRainbow,
        Effect::Gradient,
        Effect::Wave,
        Effect::Blocks,
        Effect::Comet,
        Effect::RainbowComet,
        Effect::TwinComet,
        Effect::Snake,
        Effect::Chase,
        Effect::Scanner,
        Effect::Yoyo,
        Effect::Fill,
        Effect::Stack,
        Effect::Explode,
        Effect::Gather,
        Effect::Radiate,
        Effect::Shake,
        Effect::Claws,
        Effect::Siren,
        Effect::Helix,
        Effect::Balls,
        Effect::Pendulum,
        Effect::Radar,
        Effect::Chess,
        Effect::Fire,
        Effect::Candle,
        Effect::Lava,
        Effect::Aurora,
        Effect::Plasma,
        Effect::Kaleidoscope,
        Effect::Tide,
        Effect::Dawn,
        Effect::Rain,
        Effect::Code,
        Effect::Ripple,
        Effect::Twinkle,
        Effect::ShootingStar,
        Effect::Lightning,
        Effect::Confetti,
        Effect::SoundLevel,
        Effect::SoundPulse,
        Effect::SoundWave,
        Effect::Processor,
        Effect::GraphicsLoad,
        Effect::Graphics,
    ];

    pub fn family(self) -> Family {
        match self {
            Effect::Static | Effect::Paint | Effect::Breathing | Effect::RainbowBreathing | Effect::Heartbeat | Effect::Flash | Effect::DoubleFlash => Family::Simple,
            Effect::Cycle | Effect::Random | Effect::Neon | Effect::StillRainbow | Effect::Tour => Family::Simple,
            Effect::Fire | Effect::Aurora | Effect::Plasma | Effect::Rain | Effect::Ripple => Family::Ambient,
            Effect::Twinkle | Effect::ShootingStar | Effect::Lightning | Effect::Confetti => Family::Ambient,
            Effect::Candle | Effect::Lava | Effect::Kaleidoscope | Effect::Tide | Effect::Dawn | Effect::Code => Family::Ambient,
            Effect::SoundLevel | Effect::SoundPulse | Effect::SoundWave | Effect::Processor | Effect::GraphicsLoad | Effect::Graphics => Family::Reactive,
            _ => Family::Motion,
        }
    }

    /// Todos os LEDs têm a mesma cor em cada instante.
    pub fn even(self) -> bool {
        matches!(self, Effect::Static | Effect::Breathing | Effect::Heartbeat | Effect::Flash | Effect::DoubleFlash | Effect::Cycle | Effect::Random | Effect::Neon)
    }

    pub fn hears(self) -> bool {
        matches!(self, Effect::SoundLevel | Effect::SoundPulse | Effect::SoundWave)
    }

    pub fn traits(self) -> Traits {
        let t = |name, colors, animated, direction, size| Traits { name, colors, animated, direction, size };
        match self {
            Effect::Static => t("Fixo", (1, 1), false, false, None),
            Effect::Paint => t("Pintar", (1, CANVAS), false, false, None),
            Effect::Breathing => t("Respirar", (1, 6), true, false, None),
            Effect::Cycle => t("Ciclo de cores", (2, 6), true, false, None),
            Effect::Rainbow => t("Arco-íris", (0, 0), true, true, Some("Largura")),
            Effect::Gradient => t("Degradê", (2, 6), true, true, Some("Largura")),
            Effect::Wave => t("Onda", (1, 6), true, true, Some("Largura")),
            Effect::Comet => t("Cometa", (1, 6), true, true, Some("Cauda")),
            Effect::Scanner => t("Varredura", (1, 6), true, false, Some("Largura")),
            Effect::Ripple => t("Ondulação", (1, 6), true, false, Some("Largura")),
            Effect::Rain => t("Chuva", (1, 6), true, true, Some("Quantidade")),
            Effect::Stack => t("Empilhar", (1, 6), true, true, None),
            Effect::Twinkle => t("Estrelas", (2, 6), true, false, Some("Quantidade")),
            Effect::Confetti => t("Confete", (1, 6), true, false, Some("Quantidade")),
            Effect::Fire => t("Fogo", (3, 3), true, false, Some("Altura")),
            Effect::Aurora => t("Aurora", (2, 6), true, false, Some("Largura")),
            Effect::Plasma => t("Plasma", (2, 6), true, false, Some("Largura")),
            Effect::Heartbeat => t("Batimento", (1, 6), true, false, None),
            Effect::RainbowBreathing => t("Respirar arco-íris", (0, 0), true, true, Some("Largura")),
            Effect::Flash => t("Piscar", (1, 6), true, false, Some("Duração")),
            Effect::DoubleFlash => t("Piscar duplo", (1, 6), true, false, None),
            Effect::Lightning => t("Relâmpago", (1, 6), true, false, Some("Quantidade")),
            Effect::Random => t("Aleatório", (0, 0), true, false, None),
            Effect::StillRainbow => t("Arco-íris parado", (0, 0), false, true, Some("Largura")),
            Effect::ColdRainbow => t("Arco-íris frio", (0, 0), true, true, Some("Largura")),
            Effect::Blocks => t("Três cores", (2, 6), true, true, None),
            Effect::RainbowComet => t("Cometa arco-íris", (0, 0), true, true, Some("Cauda")),
            Effect::TwinComet => t("Cometa duplo", (1, 6), true, false, Some("Cauda")),
            Effect::ShootingStar => t("Estrela cadente", (2, 6), true, true, Some("Cauda")),
            Effect::Yoyo => t("Ioiô", (1, 6), true, false, Some("Cauda")),
            Effect::Chase => t("Corrida", (1, 6), true, true, Some("Distância")),
            Effect::Snake => t("Serpente", (1, 6), true, true, Some("Comprimento")),
            Effect::Fill => t("Preencher", (2, 6), true, true, None),
            Effect::Explode => t("Explosão", (1, 6), true, false, Some("Largura")),
            Effect::Gather => t("Recolher", (1, 6), true, false, Some("Largura")),
            Effect::Shake => t("Vibrar", (1, 6), true, false, Some("Largura")),
            Effect::Radiate => t("Irradiar", (1, 6), true, false, Some("Largura")),
            Effect::Claws => t("Garras", (1, 6), true, false, None),
            Effect::SoundLevel => t("Nível do som", (1, 6), true, true, Some("Sensibilidade")),
            Effect::SoundPulse => t("Pulso do som", (1, 6), true, false, Some("Sensibilidade")),
            Effect::SoundWave => t("Onda do som", (1, 6), true, true, Some("Sensibilidade")),
            Effect::Processor => t("Uso do processador", (2, 6), true, false, None),
            Effect::GraphicsLoad => t("Uso da placa de vídeo", (2, 6), true, false, None),
            Effect::Graphics => t("Temperatura", (2, 6), true, false, None),
            Effect::Tour => t("Passar por todos", (0, 0), true, false, None),
            Effect::Siren => t("Sirene", (2, 6), true, false, None),
            Effect::Candle => t("Vela", (1, 3), true, false, Some("Vento")),
            Effect::Lava => t("Lava", (2, 6), true, false, Some("Tamanho")),
            Effect::Tide => t("Maré", (2, 6), true, true, Some("Altura")),
            Effect::Code => t("Código", (1, 6), true, true, Some("Quantidade")),
            Effect::Neon => t("Néon falhando", (1, 6), true, false, Some("Falhas")),
            Effect::Balls => t("Bolas", (1, 6), true, true, Some("Tamanho")),
            Effect::Pendulum => t("Pêndulo", (1, 6), true, false, Some("Largura")),
            Effect::Helix => t("Hélice", (2, 6), true, true, Some("Voltas")),
            Effect::Kaleidoscope => t("Caleidoscópio", (2, 6), true, false, Some("Largura")),
            Effect::Radar => t("Radar", (1, 6), true, true, Some("Rastro")),
            Effect::Dawn => t("Amanhecer", (2, 6), true, false, None),
            Effect::Chess => t("Xadrez", (2, 6), true, false, Some("Casas")),
        }
    }

    /// Como o efeito vem antes de a pessoa mexer.
    pub fn default_tune(self) -> Tune {
        let colors: &[Rgb] = match self {
            Effect::Static => &[Rgb(45, 212, 191)],
            Effect::Paint => &[
                Rgb(255, 60, 60),
                Rgb(255, 150, 40),
                Rgb(255, 220, 60),
                Rgb(70, 220, 100),
                Rgb(40, 210, 210),
                Rgb(60, 120, 255),
                Rgb(150, 80, 255),
                Rgb(255, 70, 180),
            ],
            Effect::Breathing => &[Rgb(45, 212, 191), Rgb(96, 120, 255)],
            Effect::Cycle => &[Rgb(255, 40, 60), Rgb(255, 180, 0), Rgb(40, 220, 90), Rgb(40, 140, 255), Rgb(190, 60, 255)],
            Effect::Rainbow => &[],
            Effect::Gradient => &[Rgb(255, 60, 110), Rgb(255, 150, 40), Rgb(120, 60, 255)],
            Effect::Wave => &[Rgb(0, 160, 255), Rgb(0, 255, 190)],
            Effect::Comet => &[Rgb(90, 200, 255), Rgb(255, 90, 200)],
            Effect::Scanner => &[Rgb(255, 30, 30)],
            Effect::Ripple => &[Rgb(0, 200, 255), Rgb(130, 90, 255)],
            Effect::Rain => &[Rgb(70, 160, 255), Rgb(190, 230, 255)],
            Effect::Stack => &[Rgb(255, 170, 40), Rgb(255, 70, 90), Rgb(70, 160, 255)],
            Effect::Twinkle => &[Rgb(30, 50, 150), Rgb(255, 255, 255)],
            Effect::Confetti => &[Rgb(255, 60, 90), Rgb(255, 200, 40), Rgb(60, 230, 130), Rgb(70, 150, 255), Rgb(210, 90, 255)],
            Effect::Fire => &[Rgb(200, 20, 0), Rgb(255, 110, 0), Rgb(255, 220, 120)],
            Effect::Aurora => &[Rgb(0, 255, 150), Rgb(0, 150, 255), Rgb(150, 60, 255)],
            Effect::Plasma => &[Rgb(255, 0, 130), Rgb(80, 40, 255), Rgb(0, 210, 255)],
            Effect::Heartbeat => &[Rgb(255, 20, 50)],
            Effect::RainbowBreathing | Effect::Random | Effect::StillRainbow | Effect::ColdRainbow | Effect::RainbowComet | Effect::Tour => &[],
            Effect::Flash => &[Rgb(255, 255, 255)],
            Effect::DoubleFlash => &[Rgb(255, 30, 40), Rgb(40, 110, 255)],
            Effect::Lightning => &[Rgb(210, 225, 255), Rgb(150, 120, 255)],
            Effect::Blocks => &[Rgb(255, 40, 60), Rgb(40, 220, 100), Rgb(50, 120, 255)],
            Effect::TwinComet => &[Rgb(255, 120, 30), Rgb(40, 160, 255)],
            Effect::ShootingStar => &[Rgb(20, 40, 130), Rgb(230, 240, 255)],
            Effect::Yoyo => &[Rgb(190, 80, 255), Rgb(60, 220, 255)],
            Effect::Chase => &[Rgb(255, 170, 40)],
            Effect::Snake => &[Rgb(60, 230, 110), Rgb(255, 210, 60)],
            Effect::Fill => &[Rgb(255, 60, 90), Rgb(60, 140, 255), Rgb(255, 200, 60)],
            Effect::Explode => &[Rgb(255, 110, 20), Rgb(255, 40, 80)],
            Effect::Gather => &[Rgb(40, 200, 255), Rgb(160, 90, 255)],
            Effect::Shake => &[Rgb(255, 60, 60), Rgb(255, 210, 60)],
            Effect::Radiate => &[Rgb(255, 80, 16), Rgb(255, 190, 80)],
            Effect::Claws => &[Rgb(120, 255, 60)],
            Effect::SoundLevel => &[Rgb(40, 220, 110), Rgb(255, 210, 50), Rgb(255, 50, 50)],
            Effect::SoundPulse => &[Rgb(255, 60, 150), Rgb(110, 90, 255)],
            Effect::SoundWave => &[Rgb(0, 210, 255), Rgb(190, 70, 255)],
            Effect::Siren => &[Rgb(255, 20, 20), Rgb(20, 60, 255)],
            Effect::Candle => &[Rgb(255, 60, 0), Rgb(255, 150, 40), Rgb(255, 220, 140)],
            Effect::Lava => &[Rgb(90, 0, 0), Rgb(255, 50, 0), Rgb(255, 170, 30)],
            Effect::Tide => &[Rgb(0, 30, 90), Rgb(0, 130, 200), Rgb(220, 255, 255)],
            Effect::Code => &[Rgb(0, 220, 70)],
            Effect::Neon => &[Rgb(255, 40, 160)],
            Effect::Balls => &[Rgb(255, 70, 70), Rgb(70, 200, 255), Rgb(255, 210, 60)],
            Effect::Pendulum => &[Rgb(255, 190, 80), Rgb(255, 80, 60)],
            Effect::Helix => &[Rgb(0, 200, 255), Rgb(255, 60, 200)],
            Effect::Kaleidoscope => &[Rgb(255, 40, 120), Rgb(255, 190, 40), Rgb(40, 200, 255), Rgb(130, 60, 255)],
            Effect::Radar => &[Rgb(40, 255, 120)],
            Effect::Dawn => &[Rgb(20, 20, 90), Rgb(200, 50, 110), Rgb(255, 130, 50), Rgb(255, 225, 170)],
            Effect::Chess => &[Rgb(255, 80, 16), Rgb(60, 90, 255)],
            Effect::Processor | Effect::GraphicsLoad | Effect::Graphics => &[Rgb(40, 140, 255), Rgb(60, 220, 120), Rgb(255, 190, 40), Rgb(255, 40, 40)],
        };
        Tune { colors: colors.to_vec(), ..Tune::default() }
    }

    /// Deixa os ajustes dentro do que o efeito aceita: arquivo editado à mão não derruba o motor.
    pub fn fit(self, mut tune: Tune) -> Tune {
        let (min, max) = self.traits().colors;
        let own = self.default_tune().colors;
        tune.colors.truncate(max);
        while tune.colors.len() < min {
            tune.colors.push(own.get(tune.colors.len()).copied().unwrap_or(Rgb(255, 255, 255)));
        }
        tune.speed = tune.speed.min(100);
        tune.size = tune.size.min(100);
        tune
    }

    /// Pinta os LEDs como eles estão em `seconds`.
    pub fn render(self, tune: &Tune, seconds: f64, live: &Live, out: &mut [Color]) {
        let own;
        let source = if tune.colors.len() < self.traits().colors.0 { own = self.fit(tune.clone()).colors; &own } else { &tune.colors };
        if self == Effect::Paint {
            // Cada LED com a cor que a pessoa pôs nele. Numa peça maior que a pintura, ela recomeça.
            out.iter_mut().zip(source.iter().cycle()).for_each(|(led, c)| *led = c.color());
            return;
        }
        let mut list = [BLACK; 6];
        let used = source.len().min(6);
        for (to, from) in list.iter_mut().zip(source) {
            *to = from.color();
        }
        let c = &list[..used.max(1)];
        let t = seconds * pace(tune.speed);
        if self == Effect::Tour {
            return tour(t, live, out);
        }
        // Dá a volta a cada 4 horas e meia: com números grandes demais a conta perde a finura e a luz anda aos trancos.
        let t = t.rem_euclid(16_384.0) as f32;
        let s = f32::from(tune.size.min(100)) / 100.0;
        let n = out.len().max(1) as f32;
        for (i, led) in out.iter_mut().enumerate() {
            let x = if tune.reverse { 1.0 - (i as f32 + 1.0) / n } else { i as f32 / n };
            *led = self.paint(c, t, s, x, i as u32, n, live).map(|v| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(self, c: &[Color], t: f32, s: f32, x: f32, i: u32, n: f32, live: &Live) -> Color {
        // O meio do LED, e a distância dele ao centro da peça: 0 no meio, 1 na ponta.
        let mid = x + 0.5 / n;
        let far = (mid - 0.5).abs() * 2.0;
        match self {
            Effect::Static => c[0],
            Effect::Breathing => {
                let f = t * 0.22;
                let v = 0.5 - 0.5 * (f.fract() * TAU).cos();
                scale(pick(c, f as u32), 0.02 + 0.98 * v.powf(1.5))
            }
            Effect::Cycle => pal(c, t * 0.09),
            Effect::Rainbow => hsv(x * (2.0 - 1.7 * s) - t * 0.18, 1.0, 1.0),
            Effect::Gradient => pal(c, x * (2.0 - 1.6 * s) - t * 0.08),
            Effect::Wave => {
                let v = 0.5 + 0.5 * (TAU * (x * (4.0 - 3.0 * s).round() - t * 0.45)).sin();
                scale(pal(c, x - t * 0.12), 0.05 + 0.95 * v.powf(1.6))
            }
            Effect::Comet => {
                let head = t * 0.45;
                let d = (head - x).rem_euclid(1.0);
                // A cor é a da volta em que este ponto foi aceso, e não a de agora.
                let lap = (head - d).floor().max(0.0) as u32;
                let v = (-d / (0.03 + 0.22 * s)).exp();
                mix(scale(pick(c, lap), v), [1.0; 3], 0.55 * (-d * n * 0.5).exp())
            }
            Effect::Scanner => {
                let f = t * 0.35;
                let pos = 1.0 - (2.0 * f.fract() - 1.0).abs();
                let d = (x + 0.5 / n - pos) / (0.03 + 0.16 * s);
                scale(pick(c, f as u32), (-d * d).exp())
            }
            Effect::Ripple => (0..3).fold(BLACK, |sum, j| {
                let f = t * 0.3 + j as f32 / 3.0;
                let (k, f) = (f as u32, f.fract());
                let d = around(x - hash(k, j, 1));
                let w = (d - f * 0.6) / (0.03 + 0.1 * s);
                add(sum, scale(pick(c, k + j), (-w * w).exp() * (1.0 - f) * smooth((f * 9.0).min(1.0))))
            }),
            Effect::Rain => (0..2 + (s * 8.0) as u32).fold(BLACK, |sum, j| {
                let f = t * (0.35 + 0.35 * hash(j, 0, 2)) + hash(j, 1, 2);
                let d = (f - x + hash(j, f as u32, 3)).rem_euclid(1.0);
                // A gota nasce em outro lugar a cada volta: entra e sai aos poucos.
                let life = f.fract();
                let show = smooth((life * 7.0).min(1.0)) * smooth(((1.0 - life) * 7.0).min(1.0));
                add(sum, scale(pick(c, j), (-d * 14.0).exp() * show))
            }),
            Effect::Stack => {
                const BLOCKS: u32 = 8;
                // Cada bloco anda até o fim da pilha; os de baixo andam mais. No fim, tudo se apaga aos poucos.
                let total = (BLOCKS * (BLOCKS + 1) / 2) as f32 + 3.0;
                let f = t * 5.0 / total;
                let (lap, mut at) = (f as u32, f.fract() * total);
                let here = ((x * BLOCKS as f32) as u32).min(BLOCKS - 1);
                for b in 0..BLOCKS {
                    let path = (BLOCKS - b) as f32;
                    let color = pick(c, b + lap);
                    let place = BLOCKS - 1 - b;
                    if at < path {
                        return if here == (at as u32).min(place) { color } else if here > place { pick(c, BLOCKS - 1 - here + lap) } else { BLACK };
                    }
                    at -= path;
                }
                scale(pick(c, BLOCKS - 1 - here + lap), (1.0 - at / 3.0).clamp(0.0, 1.0))
            }
            Effect::Twinkle => {
                let f = t * (0.4 + 0.4 * hash(i, 0, 4)) + 7.0 * hash(i, 1, 4);
                let k = f as u32;
                let on = hash(i, k, 5) < 0.12 + 0.6 * s;
                let v = if on { (f.fract() * PI).sin().powi(5) } else { 0.0 };
                let star = if c.len() > 1 { pick(&c[1..], (hash(i, k, 6) * 97.0) as u32) } else { [1.0; 3] };
                mix(scale(c[0], 0.35), star, v)
            }
            Effect::Confetti => {
                let f = t * (0.7 + 0.6 * hash(i, 0, 7)) + 9.0 * hash(i, 1, 7);
                let k = f as u32;
                let v = if hash(i, k, 8) < 0.15 + 0.7 * s { (1.0 - f.fract()).powi(2) } else { 0.0 };
                scale(pick(c, (hash(i, k, 9) * 97.0) as u32), v)
            }
            Effect::Fire => {
                let h = 0.6 * noise(x * 7.0, t * 2.6) + 0.4 * noise(x * 17.0 + 31.0, t * 5.2);
                let h = smooth(((h - 0.28 + 0.22 * s) / 0.6).clamp(0.0, 1.0));
                let (low, mid, high) = (c[0], c[1.min(c.len() - 1)], c[2.min(c.len() - 1)]);
                match h {
                    h if h < 0.4 => scale(low, h / 0.4),
                    h if h < 0.75 => mix(low, mid, (h - 0.4) / 0.35),
                    h => mix(mid, high, (h - 0.75) / 0.25),
                }
            }
            Effect::Aurora => {
                let wide = 5.0 - 3.5 * s;
                let v = noise(x * wide * 1.6 + 40.0, t * 0.45);
                scale(pal(c, noise(x * wide, t * 0.22) * 1.6 + t * 0.02), 0.12 + 0.88 * smooth(v))
            }
            Effect::Plasma => {
                let wide = 3.0 - 2.0 * s;
                let v = (x * TAU * wide.round() + t * 0.9).sin() + (x * TAU * (wide.round() + 1.0) - t * 1.2).sin() + (t * 0.6).sin();
                pal(c, v / 6.0 + 0.5 + t * 0.03)
            }
            Effect::Heartbeat => {
                let f = t * 0.9;
                let bump = |at: f32, w: f32| (-((f.fract() - at) / w).powi(2)).exp();
                scale(pick(c, f as u32), (0.04 + bump(0.12, 0.06) + 0.65 * bump(0.34, 0.08)).min(1.0))
            }
            Effect::RainbowBreathing => {
                let v = 0.5 - 0.5 * ((t * 0.22).fract() * TAU).cos();
                hsv(x * (1.5 - 1.2 * s) - t * 0.08, 1.0, 0.02 + 0.98 * v.powf(1.5))
            }
            Effect::Flash => {
                let f = t * 0.9;
                scale(pick(c, f as u32), flash(f.fract(), 0.05 + 0.8 * s))
            }
            Effect::DoubleFlash => {
                let f = t * 0.6;
                scale(pick(c, f as u32), flash(f.fract(), 0.13).max(flash(f.fract() - 0.24, 0.13)))
            }
            Effect::Lightning => {
                let f = t * 0.9;
                let k = f as u32;
                // Um raio são três clarões seguidos, cada um numa hora e num lugar sorteados.
                let v = (0..3).fold(0.0f32, |v, j| {
                    let late = f.fract() - 0.1 - 0.5 * hash(k, j, 10);
                    let near = 1.0 - 0.75 * smooth((around(x - hash(k, j, 11)) * 2.0).min(1.0));
                    if hash(k, j, 12) < 0.25 + 0.6 * s && late > 0.0 { v.max((-late * 16.0).exp() * near) } else { v }
                });
                add(scale(c[0], 0.05), scale(pick(c, k), v))
            }
            Effect::Random => {
                let f = t * 0.6;
                let k = f as u32;
                // Cada tom fica longe do anterior: 0,28 a 0,72 da roda.
                let tone = |k: u32| (0..k % 64).fold(hash(k / 64, 0, 13), |h, j| h + 0.28 + 0.44 * hash(k / 64, j, 14));
                mix(hsv(tone(k), 1.0, 1.0), hsv(tone(k + 1), 1.0, 1.0), smooth(((f.fract() - 0.75) * 4.0).max(0.0)))
            }
            Effect::StillRainbow => hsv(x * (2.0 - 1.7 * s), 1.0, 1.0),
            Effect::ColdRainbow => hsv(0.63 + 0.17 * (TAU * (x * (2.0 - 1.5 * s) - t * 0.16)).sin(), 1.0, 1.0),
            Effect::Blocks => {
                let p = (mid - t * 0.16).rem_euclid(1.0) * c.len() as f32;
                let k = p as u32;
                mix(pick(c, k), pick(c, k + 1), smooth(((p.fract() - 0.85) / 0.15).max(0.0)))
            }
            Effect::RainbowComet => {
                let d = (t * 0.45 - x).rem_euclid(1.0);
                hsv(x + t * 0.05, 1.0, (-d / (0.05 + 0.3 * s)).exp())
            }
            Effect::TwinComet => {
                let tail = 0.03 + 0.2 * s;
                let one = (t * 0.4 - x).rem_euclid(1.0);
                let two = (t * 0.4 + mid).rem_euclid(1.0);
                add(scale(c[0], (-one / tail).exp()), scale(pick(c, 1), (-two / tail).exp()))
            }
            Effect::ShootingStar => {
                let f = t * 0.55;
                let k = f as u32;
                // Cruza rápido, com um rastro longo, e o céu fica quieto até a próxima.
                let d = f.fract() * 2.6 - 0.3 * hash(k, 0, 15) - x;
                let trail = if d < 0.0 { (d * 40.0).exp() } else { (-d / (0.08 + 0.3 * s)).exp() };
                let still = hash(i, 3, 16) * (0.6 + 0.4 * (t * (0.8 + hash(i, 4, 16)) + 9.0 * hash(i, 5, 16)).sin());
                let star = pick(&c[1.min(c.len() - 1)..], k);
                add(scale(c[0], 0.25 + 0.5 * still.max(0.0)), scale(star, trail * smooth(((1.0 - f.fract()) * 8.0).min(1.0))))
            }
            Effect::Yoyo => {
                let place = |f: f32| 0.5 - 0.5 * (f * TAU).cos();
                let f = t * 0.3;
                let v = (0..8).fold(0.0f32, |v, j| {
                    let d = (mid - place((f - j as f32 * (0.006 + 0.012 * s)).max(0.0))) / 0.07;
                    v.max((-d * d).exp() * 0.72f32.powi(j))
                });
                scale(pal(c, f * 0.5), v)
            }
            Effect::Chase => {
                let gap = 3.0 + (s * 5.0).round();
                let p = (x * n + 0.001 - t * 5.0).rem_euclid(gap);
                let near = p.min(gap - p);
                let k = ((x * n - t * 5.0) / gap).round().rem_euclid(c.len() as f32) as u32;
                scale(pick(c, k), (1.0 - near).clamp(0.0, 1.0).powf(0.7))
            }
            Effect::Snake => {
                let head = t * 0.3;
                let d = (head - x).rem_euclid(1.0);
                let long = 0.15 + 0.5 * s;
                let edge = smooth(((long - d) * n * 0.6).clamp(0.0, 1.0));
                scale(mix(c[0], pick(c, 1), (d / long).min(1.0)), edge * (1.0 - 0.45 * (d / long).min(1.0)))
            }
            Effect::Fill => {
                let f = t * 0.35;
                let k = f as u32;
                let done = smooth(((f.fract() * 1.15 - x) * n * 0.7).clamp(0.0, 1.0));
                mix(pick(c, k), pick(c, k + 1), done)
            }
            Effect::Explode => {
                let f = t * 0.6;
                let r = 1.0 - (1.0 - f.fract()).powi(3);
                let w = 0.12 + 0.3 * s;
                let ring = (-((far - r * 1.1) / w).powi(2)).exp();
                let core = (-f.fract() * 14.0).exp() * (1.0 - 0.6 * far);
                scale(pick(c, f as u32), (ring * (1.0 - f.fract()).powf(0.7)).max(core))
            }
            Effect::Gather => {
                let f = t * 0.55;
                let r = 1.15 - 1.3 * f.fract().powi(2);
                let w = 0.1 + 0.25 * s;
                let ring = if far > r { (-(far - r) / (w * 2.5)).exp() } else { (-((far - r) / (w * 0.5)).powi(2)).exp() };
                scale(pick(c, f as u32), ring * smooth((f.fract() * 6.0).min(1.0)) * smooth(((1.0 - f.fract()) * 6.0).min(1.0)))
            }
            Effect::Shake => {
                let f = t * 0.5;
                let place = 0.5 + 0.42 * (f.fract() * TAU * 4.0).sin() * (1.0 - f.fract()).powi(2);
                let d = (mid - place) / (0.06 + 0.2 * s);
                scale(pick(c, f as u32), (-d * d).exp() * smooth(((1.0 - f.fract()) * 8.0).min(1.0)) * smooth((f.fract() * 12.0).min(1.0)))
            }
            Effect::Radiate => {
                let v = 0.5 + 0.5 * (TAU * (far * (2.2 - 1.5 * s) - t * 0.5)).sin();
                scale(pal(c, far * 0.5 - t * 0.12), 0.04 + 0.96 * v.powf(1.8))
            }
            Effect::Claws => {
                let f = t * 0.5;
                // Três riscos, um depois do outro, que somem devagar.
                let v = (0..3).fold(0.0f32, |v, j| {
                    let late = f.fract() - 0.08 - j as f32 * 0.09;
                    let d = (mid - (j as f32 * 2.0 + 1.0) / 6.0) * 6.0;
                    let shape = (1.15 - d.abs()).clamp(0.0, 1.0);
                    if late > 0.0 { v.max(shape * smooth((late * 25.0).min(1.0)) * (-late * 4.5).exp()) } else { v }
                });
                scale(pick(c, f as u32), v)
            }
            Effect::SoundLevel => {
                let level = heard(live.sound[0], s);
                scale(ramp(c, mid), 0.03 + 0.97 * smooth(((level - x) * n * 0.6).clamp(0.0, 1.0)))
            }
            Effect::SoundPulse => scale(pal(c, t * 0.05 + mid * 0.15), 0.04 + 0.96 * heard(live.sound[0], s)),
            Effect::SoundWave => {
                let at = far * (Live::PAST - 1) as f32;
                let k = (at as usize).min(Live::PAST - 2);
                let level = heard(live.sound[k] + (live.sound[k + 1] - live.sound[k]) * at.fract(), s);
                scale(pal(c, far * 0.6 - t * 0.04), 0.03 + 0.97 * level)
            }
            Effect::Processor => reading(c, live.processor, x, t),
            Effect::GraphicsLoad => reading(c, live.graphics_load, x, t),
            Effect::Graphics => reading(c, (live.graphics - 30.0) / 50.0, x, t),
            Effect::Siren => {
                let f = t * 0.8;
                let k = f as u32;
                // Três clarões de um lado, três do outro.
                let side = u32::from(f.fract() >= 0.5);
                let beat = (f.fract() * 2.0).fract() * 3.0;
                let lit = if u32::from(mid >= 0.5) == side { flash(beat.fract(), 0.4) } else { 0.0 };
                scale(pick(c, k * 2 + side), 0.03 + 0.97 * lit)
            }
            Effect::Candle => {
                let wind = 1.0 + 3.0 * s;
                let whole = noise(t * wind, 5.0) * 0.6 + noise(t * wind * 2.7, 8.0) * 0.4;
                let v = (whole * 0.75 + 0.35 * noise(x * 4.0, t * wind * 1.3) + 0.1).clamp(0.0, 1.0);
                scale(ramp(c, v), 0.35 + 0.65 * v)
            }
            Effect::Lava => {
                let wide = 4.5 - 3.4 * s;
                let v = noise(x * wide + (t * 0.17).sin() * 1.5, t * 0.3) * 0.65 + noise(x * wide * 0.5 + 20.0, t * 0.17 + 7.0) * 0.35;
                ramp(c, smooth(((v - 0.25) / 0.5).clamp(0.0, 1.0)))
            }
            Effect::Tide => {
                let wave = |k: f32, p: f32, w: f32| (TAU * (x * k - t * p) + w).sin();
                let v = 0.5 + 0.22 * wave(1.0, 0.13, 0.0) + 0.16 * wave(2.0, 0.21, 1.3) + 0.12 * wave(3.0, 0.34, 4.0);
                // A crista leva a última cor da lista.
                let foam = smooth(((v - 0.86 + 0.3 * s) / 0.16).clamp(0.0, 1.0));
                let deep = &c[..(c.len() - 1).max(1)];
                mix(scale(ramp(deep, v), 0.45 + 0.55 * v), c[c.len() - 1], foam * 0.85)
            }
            Effect::Code => (0..2 + (s * 5.0) as u32).fold(scale(c[0], 0.03), |sum, j| {
                let f = t * (0.22 + 0.3 * hash(j, 0, 20)) + hash(j, 1, 20);
                let d = (f - x).rem_euclid(1.0);
                // Cada letra pisca por conta própria dentro do rastro.
                let glyph = 0.55 + 0.45 * (hash(i, (t * 5.0) as u32, 21) * TAU).sin().abs();
                let body = scale(pick(c, j), (-d * 5.0).exp() * glyph);
                add(sum, mix(body, [1.0; 3], 0.75 * (-d * n * 0.9).exp()))
            }),
            Effect::Neon => {
                let f = t * 0.35;
                let k = f as u32;
                // De tempos em tempos ele falha: uma rajada de apagões curtos, e volta.
                let bad = hash(k, 0, 22) < 0.25 + 0.7 * s && f.fract() < 0.45;
                let v = if bad { 0.12 + 0.88 * smooth(((noise(t * 13.0, 2.0) - 0.42) / 0.12).clamp(0.0, 1.0)) } else { 1.0 };
                scale(pick(c, k), v * (0.96 + 0.04 * (t * 40.0).sin()))
            }
            Effect::Balls => (0..3).fold(BLACK, |sum, j| {
                // Sobe e cai como uma bola de verdade, cada uma no seu ritmo.
                let f = (t * (0.42 + 0.11 * j as f32) + hash(j, 0, 23)).fract();
                let high = 4.0 * f * (1.0 - f) * (0.95 - 0.12 * j as f32);
                let d = (mid - high) / (0.035 + 0.1 * s);
                add(sum, scale(pick(c, j), (-d * d).exp()))
            }),
            Effect::Pendulum => {
                let place = 0.5 + 0.44 * (t * 1.6).sin();
                let d = (mid - place) / (0.05 + 0.2 * s);
                // No fundo do balanço ele vai mais depressa e brilha mais.
                let fast = (t * 1.6).cos().abs();
                scale(pal(c, 0.5 * place), (-d * d).exp() * (0.55 + 0.45 * fast))
            }
            Effect::Helix => {
                let turns = 1.0 + (s * 3.0).round();
                let a = TAU * (x * turns - t * 0.3);
                let (front, back) = (0.5 + 0.5 * a.sin(), 0.5 - 0.5 * a.sin());
                add(scale(c[0], front.powi(3)), scale(pick(c, 1), back.powi(3)))
            }
            Effect::Kaleidoscope => {
                let wide = 3.2 - 2.4 * s;
                let r = 1.0 - far;
                let v = (r * wide * 2.0 + t * 0.35).sin() + (r * wide * 3.1 - t * 0.5).sin() + (t * 0.23).cos();
                scale(pal(c, v * 0.22 + t * 0.03), 0.35 + 0.65 * smooth(0.5 + 0.5 * (r * wide * 4.0 - t * 0.9).sin()))
            }
            Effect::Radar => {
                let turn = t * 0.28;
                let d = (turn - x).rem_euclid(1.0);
                let sweep = (-d / (0.06 + 0.3 * s)).exp();
                // Os alvos acendem quando o feixe passa e vão sumindo.
                let hit = if hash(i, (turn - d).floor().max(0.0) as u32, 24) < 0.22 { (-d * 2.2).exp() } else { 0.0 };
                add(scale(c[0], 0.04 + 0.8 * sweep), scale(pick(c, 1), hit))
            }
            Effect::Dawn => {
                let f = t * 0.05;
                // O sol nasce do meio, sobe e se põe.
                let sun = 0.5 - 0.5 * (f.fract() * TAU).cos();
                ramp(c, (sun * 1.25 - far * 0.35 * (1.0 - sun)).clamp(0.0, 1.0)).map(|v| v * (0.25 + 0.75 * sun))
            }
            Effect::Chess => {
                let wide = 1 + (s * 3.0).round() as u32;
                let f = t * 0.7;
                let (k, turn) = (f as u32, smooth(((f.fract() - 0.72) / 0.28).max(0.0)));
                mix(pick(c, i / wide + k), pick(c, i / wide + k + 1), turn)
            }
            // Quem os desenha é o `render`.
            Effect::Tour | Effect::Paint => BLACK,
        }
    }
}

/// Quantas vezes o ritmo normal: 0 anda a um quarto dele; 100, a quatro vezes.
pub fn pace(speed: u8) -> f64 {
    0.25 * 16f64.powf(f64::from(speed.min(100)) / 100.0)
}

/// Um efeito depois do outro, com as cores de cada um.
fn tour(t: f64, live: &Live, out: &mut [Color]) {
    let list: Vec<Effect> = Effect::ALL.into_iter().filter(|e| e.traits().animated && *e != Effect::Tour && e.family() != Family::Reactive).collect();
    let f = t / 9.0;
    let at = f.fract() as f32;
    let effect = list[f as u64 as usize % list.len()];
    effect.render(&effect.default_tune(), t, live, out);
    let show = smooth((at * 14.0).min(1.0)) * smooth(((1.0 - at) * 14.0).min(1.0));
    out.iter_mut().for_each(|c| *c = scale(*c, show));
}

/// Acende na hora e apaga em rampa curta: `wide` é quanto da volta fica aceso.
pub(crate) fn flash(f: f32, wide: f32) -> f32 {
    if f < 0.0 { 0.0 } else { (1.0 - (f - wide) / 0.06).clamp(0.0, 1.0) }
}

/// O volume com a sensibilidade escolhida; o meio não muda nada.
pub(crate) fn heard(level: f32, s: f32) -> f32 {
    (level * 4f32.powf(s * 2.0 - 1.0)).clamp(0.0, 1.0)
}

/// A cor de uma medida (0 a 1), com um movimento leve para não parecer parada.
fn reading(c: &[Color], value: f32, x: f32, t: f32) -> Color {
    scale(ramp(c, value), 0.82 + 0.18 * (TAU * (x - t * 0.25)).sin())
}

pub(crate) fn pick(c: &[Color], at: u32) -> Color {
    c[at as usize % c.len()]
}

/// A paleta em roda: 0 é a primeira cor e 1 volta a ela.
pub(crate) fn pal(c: &[Color], at: f32) -> Color {
    let p = at.rem_euclid(1.0) * c.len() as f32;
    let i = p as usize;
    mix(c[i % c.len()], c[(i + 1) % c.len()], smooth(p.fract()))
}

/// A paleta em linha: 0 é a primeira cor e 1, a última.
fn ramp(c: &[Color], at: f32) -> Color {
    let p = at.clamp(0.0, 1.0) * (c.len() - 1) as f32;
    let i = (p as usize).min(c.len() - 1);
    mix(c[i], c[(i + 1).min(c.len() - 1)], p.fract())
}

pub(crate) fn smooth(v: f32) -> f32 {
    v * v * (3.0 - 2.0 * v)
}

/// A distância entre dois pontos da volta, de 0 a 0,5.
pub(crate) fn around(d: f32) -> f32 {
    let d = d.rem_euclid(1.0);
    d.min(1.0 - d)
}

/// Sorteio que sempre dá o mesmo resultado para os mesmos números.
pub(crate) fn hash(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ c.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

/// Ruído macio de duas entradas: a posição e o tempo.
pub(crate) fn noise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (xf, yf) = (smooth(x - xi), smooth(y - yi));
    let at = |dx: f32, dy: f32| hash((xi + dx) as i64 as u32, (yi + dy) as i64 as u32, 77);
    let top = at(0.0, 0.0) + (at(1.0, 0.0) - at(0.0, 0.0)) * xf;
    let low = at(0.0, 1.0) + (at(1.0, 1.0) - at(0.0, 1.0)) * xf;
    top + (low - top) * yf
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um PC com som tocando, a meia carga e morno.
    fn loud(at: f64) -> Live {
        Live { sound: std::array::from_fn(|i| 0.5 + 0.4 * (at.rem_euclid(60.0) as f32 * 2.0 - i as f32 * 0.1).sin()), processor: 0.5, graphics: 60.0, graphics_load: 0.5 }
    }

    fn frame(e: Effect, tune: &Tune, at: f64, n: usize) -> Vec<Color> {
        let mut out = vec![[9.0; 3]; n];
        e.render(tune, at, &loud(at), &mut out);
        out
    }

    #[test]
    fn todo_efeito_fica_na_faixa_em_qualquer_ajuste() {
        for e in Effect::ALL {
            for speed in [0, 50, 100, 255] {
                for size in [0, 50, 100, 255] {
                    for reverse in [false, true] {
                        let tune = Tune { speed, size, reverse, ..e.default_tune() };
                        for at in [0.0, 0.016, 1.5, 61.7, 3600.0, 864_000.0] {
                            for n in [0, 1, 2, 12, 120] {
                                for c in frame(e, &tune, at, n) {
                                    assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{e:?} {tune:?} {at} {c:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn todo_efeito_acende_e_os_animados_se_mexem() {
        for e in Effect::ALL {
            let tune = e.default_tune();
            let frames: Vec<_> = (0..200).map(|i| frame(e, &tune, f64::from(i) * 0.1, 40)).collect();
            assert!(frames.iter().flatten().flatten().any(|v| *v > 0.6), "{e:?} não acende");
            assert_eq!(frames.iter().any(|f| f != &frames[0]), e.traits().animated, "{e:?}");
        }
    }

    #[test]
    fn a_animacao_nao_pula_de_um_quadro_para_o_outro() {
        // Estes saltam de propósito: blocos, faíscas e clarões.
        let jumpy = [Effect::Stack, Effect::Confetti, Effect::Flash, Effect::DoubleFlash, Effect::Lightning, Effect::Explode, Effect::Tour, Effect::Neon, Effect::Siren];
        for e in Effect::ALL.into_iter().filter(|e| !jumpy.contains(e)) {
            let tune = e.default_tune();
            let mut last = frame(e, &tune, 0.0, 60);
            for i in 1..1800 {
                let now = frame(e, &tune, f64::from(i) / 60.0, 60);
                let jump = |a: &Color, b: &Color| (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f32::max);
                let mean = last.iter().zip(&now).map(|(a, b)| jump(a, b)).sum::<f32>() / 60.0;
                assert!(mean < 0.25, "{e:?} saltou {mean} no quadro {i}");
                last = now;
            }
        }
    }

    #[test]
    fn so_os_de_cor_unica_sao_iguais_em_todos_os_leds() {
        for e in Effect::ALL {
            let same = (0..300).all(|i| frame(e, &e.default_tune(), f64::from(i) * 0.05, 24).windows(2).all(|w| w[0] == w[1]));
            assert_eq!(same, e.even(), "{e:?}");
        }
    }

    #[test]
    fn a_lista_tem_todos_sem_repetir() {
        let mut names: Vec<_> = Effect::ALL.iter().map(|e| e.traits().name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Effect::ALL.len());
        // Se alguém criar um efeito e esquecer de pôr na lista, a contagem denuncia: o GraphicsLoad é o último do enum.
        assert_eq!(Effect::GraphicsLoad as usize + 1, Effect::ALL.len());
    }

    #[test]
    fn os_de_som_ficam_quietos_no_silencio() {
        for e in Effect::ALL.into_iter().filter(|e| e.hears()) {
            let mut out = [[9.0; 3]; 24];
            e.render(&e.default_tune(), 3.0, &Live::default(), &mut out);
            assert!(out.iter().flatten().all(|v| *v < 0.1), "{e:?}");
        }
    }

    #[test]
    fn a_pintura_poe_cada_cor_no_seu_led_e_recomeca_no_fim() {
        let tune = Tune { colors: vec![Rgb(255, 0, 0), Rgb(0, 255, 0), Rgb(0, 0, 255)], ..Tune::default() };
        let red = [1.0, 0.0, 0.0];
        assert_eq!(frame(Effect::Paint, &tune, 5.0, 5), [red, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], red, [0.0, 1.0, 0.0]]);
        assert_eq!(Effect::Paint.fit(Tune { colors: vec![Rgb(1, 2, 3); 999], ..Tune::default() }).colors.len(), CANVAS);
        assert_eq!(frame(Effect::Paint, &Tune::default(), 0.0, 2).len(), 2);
    }

    #[test]
    fn a_duracao_diz_quanto_o_piscar_fica_aceso() {
        let lit = |size: u8| (0..400).filter(|i| frame(Effect::Flash, &Tune { size, ..Effect::Flash.default_tune() }, f64::from(*i) * 0.01, 1)[0][0] > 0.5).count();
        assert!(lit(0) < lit(50) && lit(50) < lit(100) && lit(0) > 0 && lit(100) < 400);
    }

    #[test]
    fn a_direcao_espelha() {
        let tune = Effect::Rainbow.default_tune();
        let back = Tune { reverse: true, ..tune.clone() };
        let (a, mut b) = (frame(Effect::Rainbow, &tune, 2.0, 30), frame(Effect::Rainbow, &back, 2.0, 30));
        b.reverse();
        for (a, b) in a.iter().zip(&b) {
            assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3));
        }
    }

    #[test]
    fn a_animacao_continua_fina_depois_de_anos_ligada() {
        let tune = Effect::Rainbow.default_tune();
        let late = 1.8e9;
        let frames: Vec<_> = (0..30).map(|i| frame(Effect::Rainbow, &tune, late + f64::from(i) / 60.0, 12)).collect();
        assert!(frames.windows(2).all(|w| w[0] != w[1]));
    }

    #[test]
    fn ajuste_fora_do_limite_e_corrigido() {
        let ruim = Tune { colors: vec![], speed: 250, size: 101, reverse: false };
        let bom = Effect::Fire.fit(ruim);
        assert_eq!((bom.colors.len(), bom.speed, bom.size), (3, 100, 100));
        assert_eq!(Effect::Static.fit(Effect::Cycle.default_tune()).colors.len(), 1);
    }
}
