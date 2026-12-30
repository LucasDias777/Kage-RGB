//! A amostra de cada efeito e as tirinhas das paletas. Feitas ponto a ponto, sem placa de vídeo.

use rgb_core::color::{BLACK, mix};
use rgb_core::Color;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

pub const THUMB: (usize, usize) = (150, 44);
const THUMB_LEDS: usize = 30;

fn pixel(c: Color, alpha: u8) -> Rgba8Pixel {
    let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
    Rgba8Pixel { r, g, b, a: alpha }
}

/// A amostra do cartão: uma fita de luz com brilho macio em volta.
pub fn thumb(paint: impl FnOnce(&mut [Color])) -> Image {
    let (w, h) = THUMB;
    let mut leds = [BLACK; THUMB_LEDS];
    paint(&mut leds);
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(w as u32, h as u32);
    let columns: Vec<Color> = (0..w)
        .map(|x| {
            let at = x as f32 / (w - 1) as f32 * (THUMB_LEDS - 1) as f32;
            mix(leds[at as usize], leds[(at as usize + 1).min(THUMB_LEDS - 1)], at.fract())
        })
        .collect();
    for (y, row) in buffer.make_mut_slice().chunks_exact_mut(w).enumerate() {
        let far = ((y as f32 + 0.5) / h as f32 - 0.5).abs() * 2.0;
        let glow = 0.18 + 0.82 * (-(far / 0.42).powi(4)).exp();
        for (to, c) in row.iter_mut().zip(&columns) {
            *to = pixel(c.map(|v| 0.075 + v * glow * 0.925), 255);
        }
    }
    Image::from_rgba8(buffer)
}

/// Uma paleta como tirinha de cores lado a lado.
pub fn strip(colors: &[Color]) -> Image {
    let (w, h) = (58, 28);
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(w as u32, h as u32);
    for row in buffer.make_mut_slice().chunks_exact_mut(w) {
        for (x, to) in row.iter_mut().enumerate() {
            *to = pixel(colors[x * colors.len() / w], 255);
        }
    }
    Image::from_rgba8(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rgb_core::{Effect, Live};

    #[test]
    fn todo_efeito_tem_amostra() {
        for effect in Effect::ALL {
            assert_eq!(thumb(|leds| effect.render(&effect.default_tune(), 3.0, &Live::default(), leds)).size().width as usize, THUMB.0);
        }
    }
}
