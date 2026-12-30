//! O arquivo do modelo, gravado por tools/computador/assar.py.

pub const CHANNELS: usize = 23;

pub struct Material {
    pub color: [f32; 3],
    pub rough: f32,
    pub metal: f32,
    pub force: f32,
    pub glass: f32,
    pub coat: f32,
    pub pattern: u8,
    /// O primeiro canal de luz desta peça; 255 não acende, 254 é o LED azul do botão de ligar.
    pub light: u8,
}

pub struct Piece {
    pub name: String,
    /// Onde começa e quantos índices tem: a parte cheia e a de vidro.
    pub solid: (u32, u32),
    pub glass: (u32, u32),
    /// A caixa em volta, no espaço da peça.
    pub low: [f32; 3],
    pub high: [f32; 3],
    /// As três linhas da posição dela no gabinete. Só a dos rotores não é a identidade.
    pub place: [[f32; 4]; 3],
}

/// O ponto como a placa de vídeo o recebe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Corner {
    pub at: [i16; 4],
    pub id: [u8; 4],
    pub normal: [i8; 4],
    pub uv: [i16; 2],
    pub light: [u8; 24],
}

pub struct Model {
    pub materials: Vec<Material>,
    pub pieces: Vec<Piece>,
    /// O valor de cada canal assado quando ele está no máximo.
    pub top: [f32; CHANNELS],
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }

    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }

    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }

    fn f32(&mut self) -> f32 {
        f32::from_bits(self.u32())
    }

    fn floats<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| self.f32())
    }
}

/// Abre o arquivo: o que descreve o modelo, os pontos e os índices. Os dois últimos só passam por aqui a caminho da placa de vídeo.
pub fn open(file: &[u8]) -> (Model, Vec<Corner>, Vec<u32>) {
    let mut r = Reader(file);
    assert_eq!(r.take(4), b"KPC1", "modelo de outra versão");
    let [points, indices, materials, pieces, groups, stride] = std::array::from_fn(|_| r.u32() as usize);
    assert_eq!((groups + 1, stride), (CHANNELS, 16 + CHANNELS), "modelo de outra versão");
    let top = r.floats();
    let materials = (0..materials)
        .map(|_| {
            let [x, y, z, rough, metal, force, glass, coat] = r.floats();
            let (pattern, light) = (r.u8(), r.u8());
            r.take(2);
            Material { color: [x, y, z], rough, metal, force, glass, coat, pattern, light }
        })
        .collect();
    let pieces = (0..pieces)
        .map(|_| {
            let size = usize::from(r.u8());
            let name = String::from_utf8_lossy(r.take(size)).into_owned();
            let solid = (r.u32(), r.u32());
            let glass = (r.u32(), r.u32());
            let (low, high) = (r.floats(), r.floats());
            Piece { name, solid, glass, low, high, place: std::array::from_fn(|_| r.floats()) }
        })
        .collect();
    let size = r.u32() as usize;
    let body = miniz_oxide::inflate::decompress_to_vec_zlib(r.take(size)).expect("modelo estragado");
    // Cada coluna veio em separado, guardando só a diferença de um ponto para o outro.
    let (columns, order) = body.split_at(points * stride);
    let mut raw = vec![0u8; points * stride];
    for (c, column) in columns.chunks_exact(points).enumerate() {
        let mut v = 0u8;
        for (i, d) in column.iter().enumerate() {
            v = v.wrapping_add(*d);
            raw[i * stride + c] = v;
        }
    }
    let word = |p: &[u8], i: usize| i16::from_le_bytes([p[i], p[i + 1]]);
    let corners = raw
        .chunks_exact(stride)
        .map(|p| {
            let mut light = [0; 24];
            light[..CHANNELS].copy_from_slice(&p[16..]);
            Corner { at: [word(p, 0), word(p, 2), word(p, 4), 1], id: [p[6], p[7], p[11], 0], normal: [p[8] as i8, p[9] as i8, p[10] as i8, 0], uv: [word(p, 12), word(p, 14)], light }
        })
        .collect();
    let mut at = 0i64;
    let index = (0..indices)
        .map(|i| {
            let z = (0..4).fold(0u32, |z, b| z | u32::from(order[b * indices + i]) << (8 * b));
            at += if z & 1 == 0 { i64::from(z >> 1) } else { -(i64::from(z >> 1) + 1) };
            at as u32
        })
        .collect();
    (Model { materials, pieces, top }, corners, index)
}
