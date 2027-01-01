//! O computador em 3D: o modelo feito no Blender (tools/computador) e o desenho dele na placa de vídeo.

use std::collections::BTreeMap;

mod camera;
mod gpu;
mod model;

pub use camera::{Camera, V3};
pub use gpu::{LAMPS, LEDS, Mood, PIECES, Scene, Seat, door_blocks};
pub use model::Piece;

/// O nome de cada luminária, na ordem em que a luz foi assada.
pub const LAMP_NAMES: [&str; LAMPS] = [
    "frente-1", "frente-2", "frente-3", "lado-1", "lado-2", "baixo-1", "baixo-2", "tras", "radiador-1", "radiador-2", "radiador-3", "bomba", "memoria-1", "memoria-2",
    "memoria-3", "memoria-4", "faixa", "placa de video",
];

pub struct Viewer {
    model: model::Model,
    gpu: gpu::Gpu,
    /// A imagem que está sendo desenhada para cada lugar da tela.
    shots: BTreeMap<usize, gpu::Shot>,
}

// O Direct3D foi criado para um fio de execução só: ele pode mudar de fio, mas nunca ser usado em dois ao mesmo tempo. É o que
// `Send` sem `Sync` diz.
unsafe impl Send for Viewer {}

impl Viewer {
    pub fn new(file: &[u8]) -> Result<Viewer, String> {
        let (model, corners, order) = model::open(file);
        let gpu = gpu::Gpu::new(&model, &corners, &order).map_err(|e| e.message())?;
        Ok(Viewer { model, gpu, shots: BTreeMap::new() })
    }

    pub fn pieces(&self) -> &[Piece] {
        &self.model.pieces
    }

    /// Desenha a cena e entrega os pixels, em vermelho, verde e azul.
    pub fn draw(&mut self, scene: &Scene, size: (u32, u32), out: &mut [[u8; 3]]) -> Result<(), String> {
        let shot = self.gpu.shoot(&self.model, scene, size, None).map_err(|e| e.message())?;
        self.gpu.develop(&shot, out).map_err(|e| e.message())
    }

    /// Para o que se redesenha sem parar: começa o desenho de agora do lugar `slot` e entrega o anterior dele, que a placa já
    /// terminou. Esperar pelo de agora prenderia o processador. Só o primeiro, ou o de tamanho novo, sai na hora.
    pub fn stream(&mut self, slot: usize, scene: &Scene, size: (u32, u32), out: &mut [[u8; 3]]) -> Result<(), String> {
        let ready = self.shots.remove(&slot).filter(|s| s.size() == size);
        let first = ready.is_none();
        if let Some(shot) = &ready {
            self.gpu.develop(shot, out).map_err(|e| e.message())?;
        }
        let shot = self.gpu.shoot(&self.model, scene, size, ready).map_err(|e| e.message())?;
        if first {
            self.gpu.develop(&shot, out).map_err(|e| e.message())?;
        }
        self.shots.insert(slot, shot);
        Ok(())
    }

    /// Que peça está neste pixel da imagem.
    pub fn pick(&self, scene: &Scene, size: (u32, u32), at: (f32, f32)) -> Option<usize> {
        self.gpu.pick(&self.model, scene, size, at).ok().flatten()
    }

    /// Solta a memória de vídeo que depende do tamanho da janela.
    pub fn rest(&mut self) {
        self.shots.clear();
        self.gpu.rest();
    }
}
