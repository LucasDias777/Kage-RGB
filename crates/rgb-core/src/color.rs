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
