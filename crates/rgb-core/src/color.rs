//! Cores. As contas usam `Color` (0 a 1 por canal); o arquivo de configuração guarda `Rgb` como "#rrggbb".

use serde::{Deserialize, Serialize};

pub type Color = [f32; 3];
pub const BLACK: Color = [0.0; 3];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn parse(text: &str) -> Option<Rgb> {
        let hex = text.trim().trim_start_matches('#');
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let part = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
        Some(Rgb(part(0)?, part(2)?, part(4)?))
    }

    pub fn color(self) -> Color {
        [self.0, self.1, self.2].map(|v| f32::from(v) / 255.0)
    }

    pub fn from_color(c: Color) -> Rgb {
        let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
        Rgb(r, g, b)
    }

    /// Matiz, saturação e brilho, de 0 a 1.
    pub fn hsv(self) -> (f32, f32, f32) {
        let [r, g, b] = self.color();
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let d = max - min;
        let hue = if d == 0.0 {
            0.0
        } else if max == r {
            ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        (hue / 6.0, if max == 0.0 { 0.0 } else { d / max }, max)
    }
}

/// Em que lugar dos três bytes de um LED vai cada cor: o do vermelho, o do verde e o do azul. No arquivo são as letras na ordem em
/// que a fita as espera, como "GRB".
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Order([usize; 3]);

impl Order {
    pub const LETTERS: [char; 3] = ['R', 'G', 'B'];
    /// A mais comum das fitas.
    pub const GRB: Order = Order([1, 0, 2]);

    pub fn new(places: [usize; 3]) -> Option<Order> {
        let mut seen = places;
        seen.sort_unstable();
        (seen == [0, 1, 2]).then_some(Order(places))
    }

    /// Acendendo só o primeiro byte viu-se a cor `first`, e só o segundo, a cor `second` (0 vermelho, 1 verde, 2 azul). A que
    /// sobra é a do terceiro.
    pub fn seen(first: usize, second: usize) -> Option<Order> {
        let mut places = [2; 3];
        *places.get_mut(first)? = 0;
        *places.get_mut(second)? = 1;
        Order::new(places)
    }

    pub fn put(self, rgb: [u8; 3]) -> [u8; 3] {
        let mut out = [0; 3];
        (0..3).for_each(|k| out[self.0[k]] = rgb[k]);
        out
    }

    /// O que entregar a um chip que já troca as cores por conta própria (`chip`), para saírem dele nesta ordem.
    pub fn through(self, chip: Order, rgb: [u8; 3]) -> [u8; 3] {
        let wanted = self.put(rgb);
        chip.0.map(|place| wanted[place])
    }
}

impl TryFrom<String> for Order {
    type Error = String;
    fn try_from(text: String) -> Result<Order, String> {
        let place = |letter: char| text.chars().position(|c| c.eq_ignore_ascii_case(&letter));
        let places = Order::LETTERS.map(|l| place(l).unwrap_or(3));
        Order::new(places).filter(|_| text.len() == 3).ok_or_else(|| format!("ordem inválida: {text}"))
    }
}

impl From<Order> for String {
    fn from(order: Order) -> String {
        (0..3).filter_map(|place| order.0.iter().position(|p| *p == place)).map(|k| Order::LETTERS[k]).collect()
    }
}

impl TryFrom<String> for Rgb {
    type Error = String;
    fn try_from(text: String) -> Result<Rgb, String> {
        Rgb::parse(&text).ok_or_else(|| format!("cor inválida: {text}"))
    }
}

impl From<Rgb> for String {
    fn from(c: Rgb) -> String {
        format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
    }
}

pub fn hsv(h: f32, s: f32, v: f32) -> Color {
    let h = h.rem_euclid(1.0) * 6.0;
    [5.0f32, 3.0, 1.0].map(|n| {
        let k = (n + h) % 6.0;
        v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)
    })
}

pub fn mix(a: Color, b: Color, k: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

pub fn scale(c: Color, k: f32) -> Color {
    c.map(|v| v * k)
}

/// Soma de luzes: nunca passa do máximo e não estoura a cor.
pub fn add(a: Color, b: Color) -> Color {
    std::array::from_fn(|i| 1.0 - (1.0 - a[i].clamp(0.0, 1.0)) * (1.0 - b[i].clamp(0.0, 1.0)))
}

/// O que vai para o LED: o olho percebe o brilho em curva, e o LED o emite em linha reta.
pub fn to_led(c: Color, brightness: f32) -> [u8; 3] {
    c.map(|v| (v.clamp(0.0, 1.0).powf(2.2) * brightness.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// A cor que identifica cada peça enquanto se monta o gabinete: a mesma na luz e na tela, e nenhuma parecida com a vizinha.
pub fn badge(at: usize) -> Rgb {
    const COLORS: [Rgb; 8] =
        [Rgb(255, 0, 0), Rgb(0, 90, 255), Rgb(0, 255, 0), Rgb(255, 0, 200), Rgb(255, 190, 0), Rgb(0, 255, 230), Rgb(140, 0, 255), Rgb(255, 255, 255)];
    COLORS[at % COLORS.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cor_vai_e_volta_do_texto() {
        assert_eq!(Rgb::parse("#ff8000"), Some(Rgb(255, 128, 0)));
        assert_eq!(String::from(Rgb(255, 128, 0)), "#ff8000");
        for ruim in ["", "#fff", "#gg0000", "#ff80001", "ação!!"] {
            assert_eq!(Rgb::parse(ruim), None, "{ruim}");
        }
    }

    #[test]
    fn a_ordem_vai_e_volta_do_texto_e_leva_cada_cor_ao_lugar() {
        for text in ["RGB", "RBG", "GRB", "GBR", "BRG", "BGR"] {
            let order = Order::try_from(text.to_string()).unwrap();
            assert_eq!(String::from(order), text);
            let bytes = order.put([b'R', b'G', b'B']);
            assert_eq!(std::str::from_utf8(&bytes), Ok(text));
            // Passando por um chip que troca as cores, o que sai dele é o mesmo.
            for chip in ["RGB", "GRB", "BRG"].map(|t| Order::try_from(t.to_string()).unwrap()) {
                assert_eq!(chip.put(order.through(chip, [b'R', b'G', b'B'])), bytes, "{text}");
            }
        }
        for bad in ["", "RG", "RGG", "RGBW", "XYZ"] {
            assert!(Order::try_from(bad.to_string()).is_err(), "{bad}");
        }
    }

    #[test]
    fn as_duas_cores_vistas_dizem_a_ordem() {
        // Uma fita que espera verde, vermelho e azul mostra verde no primeiro byte e vermelho no segundo.
        assert_eq!(Order::seen(1, 0).map(String::from).as_deref(), Some("GRB"));
        assert_eq!(Order::seen(2, 0).map(String::from).as_deref(), Some("BRG"));
        assert_eq!((Order::seen(1, 1), Order::seen(3, 0)), (None, None));
    }

    #[test]
    fn matiz_vai_e_volta() {
        for c in [Rgb(255, 0, 0), Rgb(0, 255, 0), Rgb(0, 0, 255), Rgb(12, 200, 90), Rgb(255, 255, 255), Rgb(0, 0, 0), Rgb(255, 0, 128)] {
            let (h, s, v) = c.hsv();
            assert_eq!(Rgb::from_color(hsv(h, s, v)), c);
        }
    }

    #[test]
    fn o_led_apaga_no_zero_e_nao_estoura() {
        assert_eq!(to_led([0.0; 3], 1.0), [0; 3]);
        assert_eq!(to_led([9.0, 1.0, -3.0], 1.0), [255, 255, 0]);
        assert_eq!(to_led([1.0; 3], 0.0), [0; 3]);
    }
}
