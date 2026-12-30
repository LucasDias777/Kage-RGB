//! O computador em 3D: o modelo feito no Blender (tools/computador) e o desenho dele na placa de vídeo.

mod camera;
mod gpu;
mod model;

pub use camera::{Camera, V3};
pub use gpu::{LAMPS, LEDS, Mood, PIECES, Scene, door_blocks};
pub use model::Piece;

/// O nome de cada luminária, na ordem em que a luz foi assada.
pub const LAMP_NAMES: [&str; LAMPS] = [
    "frente-1", "frente-2", "frente-3", "lado-1", "lado-2", "baixo-1", "baixo-2", "tras", "radiador-1", "radiador-2", "radiador-3", "bomba", "memoria-1", "memoria-2",
    "memoria-3", "memoria-4", "faixa", "placa de video",
];

pub struct Viewer {
    model: model::Model,
    gpu: gpu::Gpu,
}

impl Viewer {
    pub fn new(file: &[u8]) -> Result<Viewer, String> {
        let (model, corners, order) = model::open(file);
        let gpu = gpu::Gpu::new(&model, &corners, &order).map_err(|e| e.message())?;
        Ok(Viewer { model, gpu })
    }

    pub fn pieces(&self) -> &[Piece] {
        &self.model.pieces
    }

    /// Desenha a cena e entrega os pixels, em vermelho, verde e azul.
    pub fn draw(&mut self, scene: &Scene, size: (u32, u32), out: &mut [[u8; 3]]) -> Result<(), String> {
        self.gpu.draw(&self.model, scene, size, out).map_err(|e| e.message())
    }

    /// Que peça está neste pixel da imagem.
    pub fn pick(&self, scene: &Scene, size: (u32, u32), at: (f32, f32)) -> Option<usize> {
        self.gpu.pick(&self.model, scene, size, at).ok().flatten()
    }

    /// Solta a memória de vídeo que depende do tamanho da janela.
    pub fn rest(&mut self) {
        self.gpu.rest();
    }
}
