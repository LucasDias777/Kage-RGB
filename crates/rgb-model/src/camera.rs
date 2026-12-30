//! De onde se olha o computador.

pub type V3 = [f32; 3];

pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// A câmera gira em torno de um ponto. Medidas em milímetros, ângulos em graus.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Camera {
    pub target: V3,
    /// 0 olha a porta de vidro; 90, a frente do gabinete.
    pub around: f32,
    /// Acima do horizonte.
    pub above: f32,
    pub distance: f32,
}

/// A abertura da lente, na vertical: longa, para o gabinete não entortar.
const LENS: f32 = 26.0;
const NEAR: f32 = 8.0;

impl Camera {
    /// A direção do alvo para o olho.
    pub fn back(&self) -> V3 {
        let (a, b) = (self.around.to_radians(), self.above.to_radians());
        [a.sin() * b.cos(), -a.cos() * b.cos(), b.sin()]
    }

    pub fn eye(&self) -> V3 {
        let back = self.back();
        std::array::from_fn(|i| self.target[i] + back[i] * self.distance)
    }

    /// Direita e cima da imagem.
    pub fn sides(&self) -> (V3, V3) {
        let (a, back) = (self.around.to_radians(), self.back());
        let right = [a.cos(), a.sin(), 0.0];
        (right, cross(back, right))
    }

    /// Do mundo para a tela, em linhas. A profundidade vai de 1, perto, a 0, no infinito: é onde o número tem mais precisão.
    pub fn view(&self, aspect: f32) -> [[f32; 4]; 4] {
        let (eye, back, (right, up)) = (self.eye(), self.back(), self.sides());
        // Janela estreita: a lente abre para o gabinete continuar inteiro.
        let zoom = 1.0 / (LENS.to_radians() / 2.0).tan() * (aspect / 1.15).min(1.0);
        let line = |v: V3, k: f32| [v[0] * k, v[1] * k, v[2] * k, -dot(v, eye) * k];
        let front = back.map(|v| -v);
        [line(right, zoom / aspect), line(up, zoom), [0.0, 0.0, 0.0, NEAR], line(front, 1.0)]
    }

    /// Onde um ponto do mundo cai na tela, de 0 a 1, com o canto em cima à esquerda.
    pub fn seen(&self, p: V3, aspect: f32) -> Option<[f32; 2]> {
        let m = self.view(aspect);
        let on = |r: &[f32; 4]| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3];
        let w = on(&m[3]);
        (w > NEAR).then(|| [on(&m[0]) / w * 0.5 + 0.5, 0.5 - on(&m[1]) / w * 0.5])
    }
}
