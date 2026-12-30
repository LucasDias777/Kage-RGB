//! Os efeitos que a pessoa monta: até quatro camadas, cada uma com uma forma, um movimento e um ritmo. Como os que já vêm
//! prontos, é só conta do instante e da posição: a janela e o motor chegam ao mesmo desenho.

use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

use crate::color::{BLACK, Color, Rgb, add, mix, scale};
use crate::effect::{Live, Tune, around, flash, hash, heard, noise, pace, pal, pick, smooth};

macro_rules! choices {
    ($(#[$doc:meta])* $name:ident { $($(#[$first:meta])? $item:ident = $label:literal),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name { $($(#[$first])? $item),* }

        impl $name {
            pub const ALL: &'static [($name, &'static str)] = &[$(($name::$item, $label)),*];

            pub fn name(self) -> &'static str {
                $name::ALL.iter().find(|(v, _)| *v == self).map_or("", |(_, n)| n)
            }
        }
    };
}

choices!(
    /// O que a camada desenha.
    Shape { #[default] Trail = "Cometa", Spot = "Ponto", Blocks = "Blocos", Waves = "Ondas", Palette = "Degradê", Solid = "Cor cheia", Sparks = "Faíscas", Cloud = "Nuvem", Flame = "Chama" }
);
choices!(
    /// Como o desenho anda.
    Motion { #[default] Run = "Corre", Bounce = "Vai e vem", Center = "Do centro", Gather = "Para o centro", Jump = "Salta", Still = "Parado" }
);
choices!(
    /// Como a força da luz muda com o tempo.
    Beat { #[default] Steady = "Fixo", Breath = "Respira", Blink = "Pisca", Heart = "Pulsa", Flicker = "Treme", Sound = "Com o som" }
);
choices!(
    /// Como a camada se junta com as de baixo.
    Blend { #[default] Add = "Soma", Over = "Cobre", Mask = "Recorta" }
);

pub const LAYERS: usize = 4;
pub const COUNT: std::ops::RangeInclusive<u8> = 1..=8;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Layer {
    pub shape: Shape,
    pub motion: Motion,
    pub beat: Beat,
    pub blend: Blend,
    /// Quantas vezes o desenho se repete na peça.
    pub count: u8,
    /// De 0 a 100, a sensibilidade de quem segue o som; 50 não muda nada.
    pub hearing: u8,
    pub tune: Tune,
}

impl Default for Layer {
    fn default() -> Layer {
        let colors = vec![Rgb(255, 80, 16), Rgb(80, 120, 255)];
        Layer { shape: Shape::default(), motion: Motion::default(), beat: Beat::default(), blend: Blend::default(), count: 1, hearing: 50, tune: Tune { colors, ..Tune::default() } }
    }
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Own {
    pub id: u32,
    pub name: String,
    pub layers: Vec<Layer>,
}

impl Own {
    pub fn hears(&self) -> bool {
        self.layers.iter().any(|l| l.beat == Beat::Sound)
    }

    /// Arquivo mexido à mão não derruba o motor.
    pub fn fit(&mut self) {
        self.layers.truncate(LAYERS);
        if self.layers.is_empty() {
            self.layers.push(Layer::default());
        }
        for l in &mut self.layers {
            l.count = l.count.clamp(*COUNT.start(), *COUNT.end());
            l.hearing = l.hearing.min(100);
            l.tune.colors.truncate(6);
            if l.tune.colors.is_empty() {
                l.tune.colors.push(Rgb(255, 255, 255));
            }
            l.tune.speed = l.tune.speed.min(100);
            l.tune.size = l.tune.size.min(100);
        }
    }

    pub fn render(&self, seconds: f64, live: &Live, out: &mut [Color]) {
        out.fill(BLACK);
        let n = out.len().max(1) as f32;
        for (at, layer) in self.layers.iter().enumerate() {
            let colors: Vec<Color> = layer.tune.colors.iter().map(|c| c.color()).collect();
            if colors.is_empty() {
                continue;
            }
            // Dá a volta a cada 4 horas e meia, como nos outros: número grande demais faria a luz andar aos trancos.
            let t = (seconds * pace(layer.tune.speed)).rem_euclid(16_384.0) as f32;
            for (i, led) in out.iter_mut().enumerate() {
                let x = if layer.tune.reverse { 1.0 - (i as f32 + 1.0) / n } else { i as f32 / n };
                let (color, power) = layer.paint(&colors, t, x, i as u32, n, live);
                let power = if power.is_finite() { power.clamp(0.0, 1.0) } else { 0.0 };
                *led = match layer.blend {
                    // A primeira camada não tem o que recortar: ela é o fundo.
                    Blend::Mask if at > 0 => scale(*led, power),
                    Blend::Over => mix(*led, color, power),
                    _ => add(*led, scale(color, power)),
                }
                .map(|v| v.clamp(0.0, 1.0));
            }
        }
    }
}

impl Layer {
    /// A cor e a força desta camada num LED.
    fn paint(&self, c: &[Color], t: f32, x: f32, i: u32, n: f32, live: &Live) -> (Color, f32) {
        let s = f32::from(self.tune.size.min(100)) / 100.0;
        let count = f32::from(self.count.max(1));
        let mid = x + 0.5 / n;
        let far = (mid - 0.5).abs() * 2.0;
        // Onde este LED cai no desenho, que tem 1 de comprimento e se repete.
        let p = match self.motion {
            Motion::Still => mid,
            Motion::Run => mid - t * 0.3,
            Motion::Bounce => mid - 0.5 - 0.42 * (t * 1.3).sin(),
            Motion::Center => far * 0.5 - t * 0.25,
            Motion::Gather => far * 0.5 + t * 0.25,
            Motion::Jump => mid + hash((t * 0.8) as u32, 0, 90),
        };
        let q = p * count;
        let cell = q.floor() as i64 as u32 & 0xFFFF;
        let (color, power) = match self.shape {
            Shape::Solid => (pal(c, t * 0.05), 1.0),
            Shape::Palette => (pal(c, q), 1.0),
            Shape::Trail => {
                // A cauda fica atrás da cabeça: para onde ele anda depende do movimento.
                let d = if self.motion == Motion::Gather { q.rem_euclid(1.0) } else { (-q).rem_euclid(1.0) };
                let lap = if self.motion == Motion::Gather { cell } else { (-q).floor() as i64 as u32 & 0xFFFF };
                (pick(c, lap), (-d / (0.04 + 0.4 * s)).exp())
            }
            Shape::Spot => {
                let d = around(q) / (0.05 + 0.3 * s);
                (pick(c, (q + 0.5).floor() as i64 as u32 & 0xFFFF), (-d * d).exp())
            }
            Shape::Blocks => {
                let wide = 0.15 + 0.7 * s;
                let f = q.rem_euclid(1.0);
                let edge = (0.7 * count / n).clamp(0.01, 0.2);
                (pick(c, cell), smooth((f / edge).min(1.0)) * smooth(((wide - f) / edge + 1.0).clamp(0.0, 1.0)))
            }
            Shape::Waves => (pal(c, q * 0.5), (0.5 + 0.5 * (q * TAU).cos()).powf(0.6 + 3.0 * (1.0 - s))),
            Shape::Sparks => {
                let f = t * (0.5 + 0.5 * hash(i, 0, 91)) + 9.0 * hash(i, 1, 91);
                let k = f as u32;
                let on = hash(i, k, 92) < 0.08 + 0.75 * s;
                (pick(c, (hash(i, k, 93) * 97.0) as u32), if on { (1.0 - f.fract()).powi(2) * smooth((f.fract() * 9.0).min(1.0)) } else { 0.0 })
            }
            Shape::Cloud => {
                let v = noise(p * count * 3.0 + 50.0, t * 0.35);
                (pal(c, noise(p * count * 1.7, t * 0.2 + 9.0) * 1.4), smooth(((v - 0.55 + 0.5 * s) / 0.45).clamp(0.0, 1.0)))
            }
            Shape::Flame => {
                let v = 0.6 * noise(mid * 6.0 * count, t * 2.6) + 0.4 * noise(mid * 15.0 * count + 31.0, t * 5.0);
                let v = smooth(((v - 0.3 + 0.25 * s) / 0.6).clamp(0.0, 1.0));
                (pal(c, v * 0.8), v)
            }
        };
        let force = match self.beat {
            Beat::Steady => 1.0,
            Beat::Breath => 0.03 + 0.97 * (0.5 - 0.5 * (t * 0.22 * TAU).cos()).powf(1.5),
            Beat::Blink => flash((t * 0.9).fract(), 0.45),
            Beat::Heart => {
                let f = (t * 0.9).fract();
                let bump = |at: f32, w: f32| (-((f - at) / w).powi(2)).exp();
                (0.08 + bump(0.12, 0.06) + 0.65 * bump(0.34, 0.08)).min(1.0)
            }
            Beat::Flicker => 0.45 + 0.55 * noise(t * 6.0, 3.0),
            Beat::Sound => 0.03 + 0.97 * heard(live.sound[0], f32::from(self.hearing.min(100)) / 100.0),
        };
        (color, power * force)
    }
}

/// Pontos de partida para quem abre o editor pela primeira vez.
pub fn starters() -> Vec<Own> {
    let layer = |shape, motion, beat, blend, count, colors: &[Rgb], speed, size| Layer {
        shape,
        motion,
        beat,
        blend,
        count,
        hearing: 50,
        tune: Tune { colors: colors.to_vec(), speed, size, reverse: false },
    };
    vec![
        Own {
            id: 1,
            name: "Cometas cruzados".into(),
            layers: vec![
                layer(Shape::Cloud, Motion::Run, Beat::Steady, Blend::Over, 1, &[Rgb(20, 10, 70), Rgb(0, 40, 90)], 30, 70),
                layer(Shape::Trail, Motion::Run, Beat::Steady, Blend::Add, 1, &[Rgb(255, 80, 16)], 55, 40),
                Layer { tune: Tune { reverse: true, ..layer(Shape::Trail, Motion::Run, Beat::Steady, Blend::Add, 1, &[Rgb(60, 160, 255)], 45, 40).tune }, ..Layer::default() },
            ],
        },
        Own {
            id: 2,
            name: "Coração de brasa".into(),
            layers: vec![
                layer(Shape::Flame, Motion::Still, Beat::Steady, Blend::Over, 1, &[Rgb(120, 10, 0), Rgb(255, 90, 0), Rgb(255, 200, 90)], 45, 60),
                layer(Shape::Waves, Motion::Center, Beat::Heart, Blend::Add, 1, &[Rgb(255, 40, 40)], 50, 50),
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(own: &Own, at: f64, n: usize) -> Vec<Color> {
        let mut out = vec![[9.0; 3]; n];
        own.render(at, &Live { sound: [0.6; Live::PAST], ..Live::default() }, &mut out);
        out
    }

    fn one(layer: Layer) -> Own {
        Own { id: 9, name: String::new(), layers: vec![layer] }
    }

    #[test]
    fn toda_combinacao_acende_e_fica_na_faixa() {
        for (shape, _) in Shape::ALL {
            for (motion, _) in Motion::ALL {
                for (beat, _) in Beat::ALL {
                    for (size, count, n) in [(0, 1, 8), (50, 2, 30), (100, 8, 5), (30, 1, 1)] {
                        let own = one(Layer { shape: *shape, motion: *motion, beat: *beat, count, tune: Tune { size, ..Layer::default().tune }, ..Layer::default() });
                        let frames: Vec<Vec<Color>> = (0..240).map(|i| frame(&own, f64::from(i) * 0.23, n)).collect();
                        assert!(frames.iter().flatten().flatten().all(|v| (0.0..=1.0).contains(v)), "{shape:?} {motion:?} {beat:?}");
                        assert!(frames.iter().flatten().flatten().any(|v| *v > 0.2) || size == 0 || n == 1, "apagado: {shape:?} {motion:?} {beat:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn quem_corre_anda_macio_de_um_quadro_para_o_outro() {
        for (shape, _) in Shape::ALL {
            for motion in [Motion::Run, Motion::Bounce, Motion::Center, Motion::Gather] {
                let own = one(Layer { shape: *shape, motion, tune: Tune { colors: vec![Rgb(255, 255, 255)], ..Tune::default() }, ..Layer::default() });
                for i in 0..200 {
                    let (a, b) = (frame(&own, f64::from(i) / 60.0, 24), frame(&own, f64::from(i + 1) / 60.0, 24));
                    // A cabeça do cometa é um corte de propósito.
                    let jumps = a.iter().zip(&b).filter(|(a, b)| (a[0] - b[0]).abs() > 0.5).count();
                    assert!(jumps <= 2, "{shape:?} {motion:?}: {jumps}");
                }
            }
        }
    }

    #[test]
    fn as_camadas_somam_cobrem_e_recortam() {
        let solid = |c: Rgb, blend| Layer { shape: Shape::Solid, blend, tune: Tune { colors: vec![c], ..Tune::default() }, ..Layer::default() };
        let mut own = Own { layers: vec![solid(Rgb(255, 0, 0), Blend::Over), solid(Rgb(0, 0, 255), Blend::Add)], ..Own::default() };
        assert_eq!(frame(&own, 1.0, 3), [[1.0, 0.0, 1.0]; 3]);
        own.layers[1].blend = Blend::Over;
        assert_eq!(frame(&own, 1.0, 3), [[0.0, 0.0, 1.0]; 3]);
        // Recortar com um cometa deixa só o pedaço dele, na cor de baixo.
        own.layers[1] = Layer { blend: Blend::Mask, ..Layer::default() };
        let cut = frame(&own, 1.0, 20);
        assert!(cut.iter().all(|c| c[1] == 0.0 && c[2] == 0.0) && cut.iter().any(|c| c[0] > 0.6) && cut.iter().any(|c| c[0] < 0.2));
    }

    #[test]
    fn a_sensibilidade_muda_o_quanto_o_som_acende() {
        let look = |hearing| {
            let own = one(Layer { shape: Shape::Solid, beat: Beat::Sound, hearing, tune: Tune { colors: vec![Rgb(255, 255, 255)], ..Tune::default() }, ..Layer::default() });
            let mut out = [BLACK; 1];
            own.render(1.0, &Live { sound: [0.3; Live::PAST], ..Live::default() }, &mut out);
            out[0][0]
        };
        assert!(look(0) < look(50) && look(50) < look(100));
    }

    #[test]
    fn estragado_volta_a_ser_valido() {
        let mut own = Own { layers: vec![Layer { count: 0, tune: Tune { colors: Vec::new(), speed: 255, size: 255, reverse: false }, ..Layer::default() }; 9], ..Own::default() };
        own.fit();
        assert_eq!((own.layers.len(), own.layers[0].count, own.layers[0].tune.colors.len(), own.layers[0].tune.speed), (LAYERS, 1, 1, 100));
        let mut empty = Own::default();
        empty.fit();
        assert_eq!(empty.layers.len(), 1);
        assert!(starters().iter().all(|o| { let mut same = o.clone(); same.fit(); same == *o }));
    }
}
