//! A amostra de cada efeito e as tirinhas das paletas. Feitas ponto a ponto, sem placa de vídeo.

use std::sync::LazyLock;

use rgb_core::color::{BLACK, mix};
use rgb_core::Color;
use slint::{Image, Rgb8Pixel, Rgba8Pixel, SharedPixelBuffer};

/// O cartão de um efeito, em pontos.
pub const CARD: (usize, usize) = (173, 74);
/// Os LEDs da fita do cartão: onde ela fica, o tamanho de cada um e o espaço entre eles.
const LEDS: usize = 14;
const STRIP: (f32, f32) = (12.0, 24.0);
const STEP: f32 = (CARD.0 as f32 - 2.0 * STRIP.0) / LEDS as f32;
const HALF: (f32, f32) = (STEP / 2.0 - 1.1, 5.0);
/// O canto redondo do cartão.
const CORNER: f32 = 8.0;
const ACCENT: Color = [1.0, 0.424, 0.2];

fn pixel(c: Color, alpha: u8) -> Rgba8Pixel {
    let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
    Rgba8Pixel { r, g, b, a: alpha }
}

fn light(c: Color) -> f32 {
    c[0].max(c[1]).max(c[2])
}

/// De 1 a 0 na largura de um ponto, com 0 na borda da figura: a serrilha some.
fn edge(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

/// Quanto um ponto está fora de um retângulo de cantos redondos; negativo, dentro.
fn outside(x: f32, y: f32, half: (f32, f32), corner: f32) -> f32 {
    let (dx, dy) = (x.abs() - half.0 + corner, y.abs() - half.1 + corner);
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - corner
}

/// O que não muda num ponto do cartão, seja qual for a luz: feito uma vez só, porque são 18 cartões à vista, 15 vezes por segundo.
struct Spot {
    /// A cor da superfície sem luz, e quanto da luz da coluna chega nela.
    ground: f32,
    near: f32,
    /// O LED que está aqui, quanto dele cobre o ponto e quanto é miolo.
    led: usize,
    inside: f32,
    core: f32,
    /// Quanto é borda no cartão comum e no escolhido.
    line: f32,
    ring: f32,
    /// Quanto do ponto é cartão; o resto, no canto redondo, é a página.
    body: f32,
}

/// Em que altura da fita está uma coluna, em LEDs.
fn along(x: usize) -> f32 {
    (x as f32 + 0.5 - STRIP.0) / STEP
}

static FACE: LazyLock<Vec<Spot>> = LazyLock::new(|| {
    let (w, h) = CARD;
    let spot = |x: usize, y: usize| {
        let dy = y as f32 + 0.5 - STRIP.1;
        let at = along(x);
        let on = (0.0..LEDS as f32).contains(&at);
        let out = outside(x as f32 + 0.5 - w as f32 / 2.0, y as f32 + 0.5 - h as f32 / 2.0, (w as f32 / 2.0, h as f32 / 2.0), CORNER);
        Spot {
            ground: 0.082 + 0.028 * y as f32 / h as f32,
            near: 0.50 * (-(dy / 15.0).powi(2)).exp() + 0.17 * (-(dy / 46.0).powi(2)).exp(),
            led: if on { at as usize } else { 0 },
            inside: if on { edge(outside((at.fract() - 0.5) * STEP, dy, HALF, 2.0)) } else { 0.0 },
            core: 0.30 * (-(dy / 3.0).powi(2)).exp(),
            line: 0.09 * (1.0 - edge(out + 1.0)),
            ring: 1.0 - edge(out + 2.0),
            body: edge(out),
        }
    };
    (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| spot(x, y)).collect()
});

/// Quanto cada LED ilumina cada coluna: de longe chega menos.
static REACH: LazyLock<Vec<[f32; LEDS]>> =
    LazyLock::new(|| (0..CARD.0).map(|x| std::array::from_fn(|i| 0.332 * (-((along(x) - 0.5 - i as f32) / 1.7).powi(2)).exp())).collect());

/// O cartão de um efeito: uma fita de LEDs acesa sobre uma superfície escura, que recebe a luz dela. No escolhido, a própria luz
/// corre pela borda. `page` é a cor de trás: com os cantos já pintados, a imagem é opaca, e a janela não gasta misturando
/// transparência em 18 cartões.
pub fn card(active: bool, page: Color, paint: impl FnOnce(&mut [Color])) -> Image {
    let (w, h) = CARD;
    let mut leds = [BLACK; LEDS];
    paint(&mut leds);
    let fall: Vec<Color> = REACH
        .iter()
        .map(|reach| reach.iter().zip(&leds).filter(|(k, _)| **k > 0.001).fold(BLACK, |sum, (k, led)| std::array::from_fn(|c| sum[c] + led[c] * k)))
        .collect();
    let ring: Vec<Color> = fall.iter().map(|c| mix(ACCENT, c.map(|v| v / light(*c).max(0.01)), (light(*c) * 2.4).min(1.0))).collect();
    let bright = leds.map(light);
    let mut buffer = SharedPixelBuffer::<Rgb8Pixel>::new(w as u32, h as u32);
    for (row, face) in buffer.make_mut_slice().chunks_exact_mut(w).zip(FACE.chunks_exact(w)) {
        for (x, (to, s)) in row.iter_mut().zip(face).enumerate() {
            let mut c: Color = fall[x].map(|v| s.ground + v * s.near);
            if s.inside > 0.0 {
                // Apagado, o LED ainda é uma pecinha que se vê; aceso, o miolo quase estoura.
                let (led, core) = (leds[s.led], s.core * bright[s.led]);
                c = mix(c, led.map(|v| 0.165 + v * 0.86 + core), s.inside);
            }
            if active && s.ring > 0.0 {
                c = mix(c, ring[x], s.ring);
            } else if s.line > 0.0 {
                c = mix(c, [1.0; 3], s.line);
            }
            if s.body < 1.0 {
                c = mix(page, c, s.body);
            }
            let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
            *to = Rgb8Pixel { r, g, b };
        }
    }
    Image::from_rgb8(buffer)
}

/// A luz que sobe da borda de baixo de um botão: um fio aceso e o clarão dele, que somem para os lados.
pub fn glow(leds: &[Color]) -> Image {
    let (w, h) = (72, 30);
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(w as u32, h as u32);
    let at = |x: usize| if leds.is_empty() { BLACK } else { leds[x * leds.len() / w] };
    let columns: Vec<(Color, f32)> = (0..w)
        .map(|x| {
            let c: Color = std::array::from_fn(|i| (0..9).map(|k| at((x + k).saturating_sub(4).min(w - 1))[i]).sum::<f32>() / 9.0);
            let side = (x.min(w - 1 - x) as f32 / (w as f32 * 0.22)).min(1.0);
            (c.map(|v| v / light(c).max(0.01)), light(c).min(1.0) * side * side * (3.0 - 2.0 * side))
        })
        .collect();
    for (y, row) in buffer.make_mut_slice().chunks_exact_mut(w).enumerate() {
        let up = (h - 1 - y) as f32;
        let strength = if up < 2.0 { 1.0 } else { 0.46 * (-(up - 2.0) / 7.5).exp() };
        for (to, (c, k)) in row.iter_mut().zip(&columns) {
            *to = pixel(*c, (strength * k * 255.0) as u8);
        }
    }
    Image::from_rgba8(buffer)
}

/// As luzes de um preset numa fita fina de cantos redondos, para a fila dos exemplos do carrossel.
pub fn ribbon(leds: &[Color], (w, h): (usize, usize)) -> Image {
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(w as u32, h as u32);
    let half = (w as f32 / 2.0, h as f32 / 2.0);
    let columns: Vec<Color> = (0..w)
        .map(|x| {
            let at = x as f32 / (w - 1).max(1) as f32 * leds.len().saturating_sub(1) as f32;
            let led = |i: usize| leds.get(i).or(leds.last()).copied().unwrap_or(BLACK);
            // Apagada, a fita ainda se vê.
            mix(led(at as usize), led(at as usize + 1), at.fract()).map(|v| 0.13 + v * 0.87)
        })
        .collect();
    for (y, row) in buffer.make_mut_slice().chunks_exact_mut(w).enumerate() {
        for (x, (to, c)) in row.iter_mut().zip(&columns).enumerate() {
            let body = edge(outside(x as f32 + 0.5 - half.0, y as f32 + 0.5 - half.1, half, half.1.min(4.0)));
            *to = pixel(*c, (body * 255.0) as u8);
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
            let card = card(true, BLACK, |leds| effect.render(&effect.default_tune(), 3.0, &Live::default(), leds));
            assert_eq!((card.size().width as usize, card.size().height as usize), CARD);
        }
    }

    #[test]
    fn o_escolhido_aparece_mesmo_com_o_efeito_apagado() {
        let corner = |active| card(active, BLACK, |_| ()).to_rgba8().unwrap().as_slice()[CARD.0 / 2];
        let (chosen, other) = (corner(true), corner(false));
        assert!(chosen.r > 200 && other.r < 60, "{chosen:?} {other:?}");
        // Sem luz não há clarão, e com ela o fio da borda acende.
        assert!(glow(&[BLACK; 4]).to_rgba8().unwrap().as_slice().iter().all(|p| p.a == 0));
        assert!(glow(&[[1.0, 0.0, 0.0]; 4]).to_rgba8().unwrap().as_slice().last().is_some_and(|p| p.a < 20));
        assert!(glow(&[]).size().width > 0);
    }

    #[test]
    fn a_fita_do_exemplo_vai_da_primeira_a_ultima_cor() {
        let ribbon = ribbon(&[[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], (60, 14)).to_rgba8().unwrap();
        let at = |x: usize, y: usize| ribbon.as_slice()[y * 60 + x];
        assert!(at(0, 7).r > 240 && at(59, 7).b > 240 && at(0, 0).a < 60 && at(30, 7).a == 255);
        assert_eq!(super::ribbon(&[], (60, 14)).size().width, 60);
    }
}
