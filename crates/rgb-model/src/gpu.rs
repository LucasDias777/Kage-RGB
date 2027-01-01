//! O desenho, em Direct3D 11, fora da tela: a janela recebe a imagem pronta. Sem placa de vídeo que sirva, o próprio Windows
//! desenha pelo processador.

use std::ffi::c_void;

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{PCSTR, Result};

use crate::LAMP_NAMES;
use crate::camera::Camera;
use crate::model::{CHANNELS, Corner, Model, Piece};

pub const PIECES: usize = 64;
/// O número do material cabe num byte.
const MATERIALS: usize = 256;
pub const LAMPS: usize = 18;
pub const LEDS: usize = 64;
/// O lado do cantinho que diz que peça está sob o mouse, em pixels.
const PROBE: usize = 9;
/// Quantas vezes a imagem é reduzida para espalhar o clarão.
const BLOOM: usize = 5;
/// Quantos tamanhos de imagem ficam prontos ao mesmo tempo: na aba Presets há dois, e ir de um ao outro não refaz nada.
const SIZES: usize = 2;
/// Os canais que não são de nenhuma peça: a luz de baixo do piso e a de estúdio, de cada componente sozinho.
const UNDER: usize = 21;
const ALONE: usize = 22;
/// A altura do piso, em milímetros.
const FLOOR: f32 = -27.2;

macro_rules! code {
    ($name:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".cso"))
    };
}

/// O que muda de um quadro para outro.
pub struct Scene<'a> {
    pub camera: Camera,
    /// O fundo da tela atrás do gabinete, de 0 a 1, como a tela mostra.
    pub back: [f32; 3],
    /// A cor dos LEDs de cada luminária, na ordem de `Model::lamps`.
    pub leds: &'a [[[f32; 3]; LEDS]; LAMPS],
    pub pieces: &'a [Mood; PIECES],
    /// Quanto as ventoinhas já giraram, em voltas.
    pub spin: f32,
    /// A porta: 0 fechada, 1 aberta.
    pub door: f32,
    /// Um componente sozinho, fora do gabinete: 0 no lugar dele, 1 na luz de estúdio.
    pub alone: f32,
    /// Quanto a imagem vai para o lado, sem girar nada: 1 é meia tela. Abre lugar para a ficha.
    pub aside: f32,
    /// Quantos pixels tem um ponto da tela: dá a grossura do contorno.
    pub scale: f32,
    pub seat: Seat,
}

/// O soquete do processador: a alavanca e o quanto ele já saiu de lá.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Seat {
    /// A alavanca: 0 abaixada, 1 em pé.
    pub lever: f32,
    /// Quantos milímetros a beirada da frente do processador, a do lado em que a alavanca é presa, veio na direção de quem olha.
    pub front: f32,
    /// O mesmo, na beirada de trás. Uma mais solta que a outra é ele inclinado, desencaixando.
    pub back: f32,
    /// No soquete em pé, a gravação dele se lê para baixo: 1 é endireitado.
    pub turn: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mood {
    pub shown: f32,
    pub light: f32,
    /// A força do contorno.
    pub marked: f32,
}

impl Default for Mood {
    fn default() -> Mood {
        Mood { shown: 1.0, light: 1.0, marked: 0.0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct FrameData {
    view: [[f32; 4]; 4],
    eye: [f32; 3],
    samples: f32,
    back: [f32; 3],
    glow: f32,
    shine: [[f32; 4]; CHANNELS],
}

#[repr(C)]
struct PieceData {
    place: [[f32; 4]; PIECES * 3],
    mood: [[f32; 4]; PIECES],
}

#[repr(C)]
struct MaterialData {
    base: [[f32; 4]; MATERIALS],
    kind: [[f32; 4]; MATERIALS],
    role: [[i32; 4]; MATERIALS],
}

#[repr(C)]
struct LedData {
    leds: [[f32; 4]; LAMPS * LEDS],
    mean: [[f32; 4]; LAMPS],
}

/// Uma imagem em que se desenha e que depois se lê.
struct Target {
    texture: ID3D11Texture2D,
    paint: ID3D11RenderTargetView,
    read: Option<ID3D11ShaderResourceView>,
    size: (u32, u32),
}

/// Tudo o que depende do tamanho da imagem.
struct Canvas {
    size: (u32, u32),
    scene_ms: Target,
    depth: ID3D11DepthStencilView,
    scene: Target,
    mark_ms: Target,
    mark: Target,
    bloom: Vec<Target>,
    done: Target,
}

/// Uma imagem que a placa já desenhou, ou ainda está desenhando, à espera de ser lida.
pub struct Shot {
    size: (u32, u32),
    out: ID3D11Texture2D,
}

pub struct Gpu {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    samples: u32,
    /// A última usada na frente.
    canvases: Vec<Canvas>,
    solid_vs: ID3D11VertexShader,
    screen_vs: ID3D11VertexShader,
    solid: ID3D11PixelShader,
    glass: ID3D11PixelShader,
    mask: ID3D11PixelShader,
    name: ID3D11PixelShader,
    resolve: ID3D11PixelShader,
    down: ID3D11PixelShader,
    up: ID3D11PixelShader,
    last: ID3D11PixelShader,
    layout: ID3D11InputLayout,
    corners: ID3D11Buffer,
    order: ID3D11Buffer,
    /// Quadro, peças, materiais, LEDs e passo.
    constants: [ID3D11Buffer; 5],
    depth_on: ID3D11DepthStencilState,
    depth_look: ID3D11DepthStencilState,
    depth_off: ID3D11DepthStencilState,
    blend_glass: ID3D11BlendState,
    blend_add: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    sampler: ID3D11SamplerState,
    /// O cantinho que diz que peça está sob o mouse.
    probe: (ID3D11RenderTargetView, ID3D11DepthStencilView, ID3D11Texture2D, ID3D11Texture2D),
}

fn made<T>(slot: Option<T>) -> T {
    slot.expect("o Direct3D disse que criou")
}

fn as_bytes<T>(value: &T) -> *const c_void {
    std::ptr::from_ref(value).cast()
}

fn texture(device: &ID3D11Device, size: (u32, u32), format: DXGI_FORMAT, samples: u32, usage: D3D11_USAGE, bind: D3D11_BIND_FLAG) -> Result<ID3D11Texture2D> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: size.0,
        Height: size.1,
        MipLevels: 1,
        ArraySize: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: samples, Quality: 0 },
        Usage: usage,
        BindFlags: bind.0 as u32,
        CPUAccessFlags: if usage == D3D11_USAGE_STAGING { D3D11_CPU_ACCESS_READ.0 as u32 } else { 0 },
        MiscFlags: 0,
    };
    let mut slot = None;
    unsafe { device.CreateTexture2D(&desc, None, Some(&mut slot))? };
    Ok(made(slot))
}

impl Shot {
    pub fn size(&self) -> (u32, u32) {
        self.size
    }
}

impl Target {
    fn new(device: &ID3D11Device, size: (u32, u32), format: DXGI_FORMAT, samples: u32, read: bool) -> Result<Target> {
        let bind = if read { D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE } else { D3D11_BIND_RENDER_TARGET };
        let texture = texture(device, size, format, samples, D3D11_USAGE_DEFAULT, bind)?;
        let (mut paint, mut view) = (None, None);
        unsafe {
            device.CreateRenderTargetView(&texture, None, Some(&mut paint))?;
            if read {
                device.CreateShaderResourceView(&texture, None, Some(&mut view))?;
            }
        }
        Ok(Target { texture, paint: made(paint), read: view, size })
    }
}

fn depth(device: &ID3D11Device, size: (u32, u32), samples: u32) -> Result<ID3D11DepthStencilView> {
    let texture = texture(device, size, DXGI_FORMAT_D32_FLOAT, samples, D3D11_USAGE_DEFAULT, D3D11_BIND_DEPTH_STENCIL)?;
    let mut view = None;
    unsafe { device.CreateDepthStencilView(&texture, None, Some(&mut view))? };
    Ok(made(view))
}

fn buffer(device: &ID3D11Device, size: usize, start: Option<*const c_void>, bind: D3D11_BIND_FLAG) -> Result<ID3D11Buffer> {
    let desc = D3D11_BUFFER_DESC {
        ByteWidth: size.next_multiple_of(16) as u32,
        Usage: if start.is_some() && bind != D3D11_BIND_CONSTANT_BUFFER { D3D11_USAGE_IMMUTABLE } else { D3D11_USAGE_DEFAULT },
        BindFlags: bind.0 as u32,
        ..Default::default()
    };
    let data = start.map(|p| D3D11_SUBRESOURCE_DATA { pSysMem: p, ..Default::default() });
    let mut slot = None;
    unsafe { device.CreateBuffer(&desc, data.as_ref().map(std::ptr::from_ref), Some(&mut slot))? };
    Ok(made(slot))
}

impl Gpu {
    pub fn new(model: &Model, corners: &[Corner], order: &[u32]) -> Result<Gpu> {
        let start = |kind: D3D_DRIVER_TYPE| {
            let (mut device, mut context) = (None, None);
            // Um fio só: o driver abriria vários, e aqui não há o que dividir.
            let flags = D3D11_CREATE_DEVICE_SINGLETHREADED | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS;
            unsafe { D3D11CreateDevice(None, kind, HMODULE::default(), flags, Some(&[D3D_FEATURE_LEVEL_11_0]), D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut context))? };
            Ok::<_, windows::core::Error>((made(device), made(context)))
        };
        let real = start(D3D_DRIVER_TYPE_HARDWARE);
        let slow = real.is_err();
        let (device, context) = real.or_else(|_| start(D3D_DRIVER_TYPE_WARP))?;
        let fits = |n: u32| unsafe { device.CheckMultisampleQualityLevels(DXGI_FORMAT_R16G16B16A16_FLOAT, n).is_ok_and(|q| q > 0) };
        let samples = if !slow && fits(8) { 8 } else if fits(4) { 4 } else { 1 };
        let vertex = |code: &[u8]| {
            let mut slot = None;
            unsafe { device.CreateVertexShader(code, None, Some(&mut slot))? };
            Ok::<_, windows::core::Error>(made(slot))
        };
        let pixel = |code: &[u8]| {
            let mut slot = None;
            unsafe { device.CreatePixelShader(code, None, Some(&mut slot))? };
            Ok::<_, windows::core::Error>(made(slot))
        };
        let field = |name: &'static std::ffi::CStr, index: u32, format: DXGI_FORMAT, at: u32| D3D11_INPUT_ELEMENT_DESC {
            SemanticName: PCSTR(name.as_ptr().cast()),
            SemanticIndex: index,
            Format: format,
            InputSlot: 0,
            AlignedByteOffset: at,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        };
        let mut fields = vec![
            field(c"POSITION", 0, DXGI_FORMAT_R16G16B16A16_SINT, 0),
            field(c"IDS", 0, DXGI_FORMAT_R8G8B8A8_UINT, 8),
            field(c"NORMAL", 0, DXGI_FORMAT_R8G8B8A8_SNORM, 12),
            field(c"UV", 0, DXGI_FORMAT_R16G16_SINT, 16),
        ];
        fields.extend((0..6).map(|i| field(c"L", i, DXGI_FORMAT_R8G8B8A8_UNORM, 20 + 4 * i)));
        let mut layout = None;
        unsafe { device.CreateInputLayout(&fields, code!("solid_vs"), Some(&mut layout))? };

        let depth_state = |on: bool, write: bool| {
            let desc = D3D11_DEPTH_STENCIL_DESC {
                DepthEnable: on.into(),
                DepthWriteMask: if write { D3D11_DEPTH_WRITE_MASK_ALL } else { D3D11_DEPTH_WRITE_MASK_ZERO },
                DepthFunc: D3D11_COMPARISON_GREATER_EQUAL,
                ..Default::default()
            };
            let mut slot = None;
            unsafe { device.CreateDepthStencilState(&desc, Some(&mut slot))? };
            Ok::<_, windows::core::Error>(made(slot))
        };
        let blend = |under: D3D11_BLEND| {
            let mut desc = D3D11_BLEND_DESC::default();
            desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: under,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ZERO,
                DestBlendAlpha: D3D11_BLEND_ONE,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let mut slot = None;
            unsafe { device.CreateBlendState(&desc, Some(&mut slot))? };
            Ok::<_, windows::core::Error>(made(slot))
        };
        let (mut raster, mut sampler) = (None, None);
        unsafe {
            let desc = D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, FrontCounterClockwise: true.into(), DepthClipEnable: true.into(), MultisampleEnable: true.into(), ..Default::default() };
            device.CreateRasterizerState(&desc, Some(&mut raster))?;
            let edge = D3D11_TEXTURE_ADDRESS_CLAMP;
            let desc = D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: edge, AddressV: edge, AddressW: edge, ComparisonFunc: D3D11_COMPARISON_NEVER, MaxLOD: f32::MAX, ..Default::default() };
            device.CreateSamplerState(&desc, Some(&mut sampler))?;
        }
        let constant = |size: usize| buffer(&device, size, None, D3D11_BIND_CONSTANT_BUFFER);
        let name = Target::new(&device, (PROBE as u32, PROBE as u32), DXGI_FORMAT_R8_UINT, 1, false)?;
        let probe = (name.paint, depth(&device, (PROBE as u32, PROBE as u32), 1)?, name.texture, texture(&device, (PROBE as u32, PROBE as u32), DXGI_FORMAT_R8_UINT, 1, D3D11_USAGE_STAGING, D3D11_BIND_FLAG(0))?);
        let gpu = Gpu {
            solid_vs: vertex(code!("solid_vs"))?,
            screen_vs: vertex(code!("screen_vs"))?,
            solid: pixel(code!("solid_ps"))?,
            glass: pixel(code!("glass_ps"))?,
            mask: pixel(code!("mask_ps"))?,
            name: pixel(code!("name_ps"))?,
            resolve: pixel(code!("resolve_ps"))?,
            down: pixel(code!("down_ps"))?,
            up: pixel(code!("up_ps"))?,
            last: pixel(code!("final_ps"))?,
            layout: made(layout),
            corners: buffer(&device, size_of_val(corners), Some(corners.as_ptr().cast()), D3D11_BIND_VERTEX_BUFFER)?,
            order: buffer(&device, size_of_val(order), Some(order.as_ptr().cast()), D3D11_BIND_INDEX_BUFFER)?,
            constants: [constant(size_of::<FrameData>())?, constant(size_of::<PieceData>())?, constant(size_of::<MaterialData>())?, constant(size_of::<LedData>())?, constant(16)?],
            depth_on: depth_state(true, true)?,
            depth_look: depth_state(true, false)?,
            depth_off: depth_state(false, false)?,
            blend_glass: blend(D3D11_BLEND_SRC_ALPHA)?,
            blend_add: blend(D3D11_BLEND_ONE)?,
            raster: made(raster),
            sampler: made(sampler),
            probe,
            samples,
            canvases: Vec::new(),
            device,
            context,
        };
        gpu.describe(model);
        Ok(gpu)
    }

    fn describe(&self, model: &Model) {
        let mut data = Box::new(MaterialData { base: [[0.0; 4]; MATERIALS], kind: [[0.0; 4]; MATERIALS], role: [[0, -1, 0, 0]; MATERIALS] });
        for (i, m) in model.materials.iter().enumerate().take(MATERIALS) {
            data.base[i] = [m.color[0], m.color[1], m.color[2], m.rough];
            data.kind[i] = [m.metal, m.force, m.glass, m.coat];
            // Os 12 primeiros grupos assados são anéis (11 ventoinhas e a bomba); depois vêm a memória, em 2 trechos, a faixa e a
            // placa de vídeo, em 3. Os quatro pentes têm o mesmo material: quem diz qual é cada um é a peça.
            let lamp = match m.light {
                l @ 0..=12 => i32::from(l),
                14 => 16,
                17 => 17,
                254 => 254,
                _ => -1,
            };
            data.role[i] = [i32::from(m.pattern), lamp, i32::from(lamp < 12), 0];
        }
        self.write(2, &*data);
    }

    fn write<T>(&self, at: usize, value: &T) {
        unsafe { self.context.UpdateSubresource(&self.constants[at], 0, None, as_bytes(value), 0, 0) };
    }

    fn canvas(&mut self, size: (u32, u32)) -> Result<()> {
        if let Some(at) = self.canvases.iter().position(|c| c.size == size) {
            self.canvases[..=at].rotate_right(1);
            return Ok(());
        }
        self.canvases.truncate(SIZES - 1);
        let (d, n) = (&self.device, self.samples);
        let deep = DXGI_FORMAT_R16G16B16A16_FLOAT;
        let mut bloom = Vec::new();
        let mut small = size;
        for _ in 0..BLOOM {
            small = ((small.0 / 2).max(1), (small.1 / 2).max(1));
            bloom.push(Target::new(d, small, DXGI_FORMAT_R11G11B10_FLOAT, 1, true)?);
        }
        let canvas = Canvas {
            size,
            scene_ms: Target::new(d, size, deep, n, true)?,
            depth: depth(d, size, n)?,
            scene: Target::new(d, size, DXGI_FORMAT_R11G11B10_FLOAT, 1, true)?,
            mark_ms: Target::new(d, size, DXGI_FORMAT_R8_UNORM, n, false)?,
            mark: Target::new(d, size, DXGI_FORMAT_R8_UNORM, 1, true)?,
            bloom,
            done: Target::new(d, size, DXGI_FORMAT_R8G8B8A8_UNORM, 1, false)?,
        };
        self.canvases.insert(0, canvas);
        Ok(())
    }

    /// Solta as imagens do tamanho da janela. Elas voltam no próximo desenho.
    pub fn rest(&mut self) {
        self.canvases.clear();
        unsafe {
            self.context.ClearState();
            self.context.Flush();
        }
    }

    fn tell(&self, model: &Model, scene: &Scene, aspect: f32) {
        let mut data = Box::new(PieceData { place: [[0.0; 4]; PIECES * 3], mood: [[0.0; 4]; PIECES] });
        for (i, piece) in model.pieces.iter().enumerate().take(PIECES) {
            let turn = if piece.name.starts_with("pas ") { spin_of(&piece.name, scene.spin) } else { 0.0 };
            let stick = piece.name.strip_prefix("memoria-").and_then(|n| n.parse::<f32>().ok()).map_or(0.0, |n| n - 1.0);
            let place = placed(piece, turn, scene.door, scene.seat);
            data.place[i * 3..i * 3 + 3].copy_from_slice(&place);
            let m = scene.pieces[i];
            data.mood[i] = [m.shown, m.light, m.marked, turn + stick];
        }
        self.write(1, &*data);

        let mut leds = Box::new(LedData { leds: [[0.0; 4]; LAMPS * LEDS], mean: [[0.0; 4]; LAMPS] });
        let mut shine = [[0.0f32; 4]; CHANNELS];
        let alone = scene.alone.clamp(0.0, 1.0);
        shine[0] = [model.top[0] * (1.0 - alone); 4];
        // Na bancada as peças pretas não têm o gabinete em volta para se destacar: a luz é um pouco mais forte.
        shine[ALONE] = [model.top[ALONE] * alone * 1.3; 4];
        // De baixo do piso ele some, e entra a luz que mostra o fundo do gabinete.
        let under = ((FLOOR + 90.0 - scene.camera.eye()[2]) / 240.0).clamp(0.0, 1.0) * (1.0 - alone);
        shine[UNDER] = [model.top[UNDER] * under, under, 0.0, 0.0];
        // Os LEDs são da tela, em sRGB; a conta da luz é linear.
        for (lamp, colors) in scene.leds.iter().enumerate() {
            let line = colors.map(|c| c.map(linear));
            for (i, c) in line.iter().enumerate() {
                leds.leds[lamp * LEDS + i] = [c[0], c[1], c[2], 0.0];
                (0..3).for_each(|k| leds.mean[lamp][k] += c[k] / LEDS as f32);
            }
            // Memória, faixa e placa de vídeo foram assadas em trechos: cada um recebe a média dos LEDs que ficam nele.
            let (first, zones) = match lamp {
                0..=11 => (1 + lamp, 1),
                12..=15 => (13, 2),
                16 => (15, 3),
                _ => (18, 3),
            };
            // A luz de uma peça some junto com ela.
            let seen = model.pieces.iter().position(|p| p.name == LAMP_NAMES[lamp]).map_or(1.0, |i| scene.pieces[i].shown);
            let share = if zones == 2 { 0.25 } else { 1.0 } * seen;
            for z in 0..zones {
                let (mut sum, mut all) = ([0.0f32; 3], 0.0);
                for (i, c) in line.iter().enumerate() {
                    let at = (i as f32 + 0.5) / LEDS as f32 * (zones as f32 - 1.0);
                    let w = if zones == 1 { 1.0 } else { (1.0 - (at - z as f32).abs()).max(0.0) };
                    all += w;
                    (0..3).for_each(|k| sum[k] += c[k] * w);
                }
                (0..3).for_each(|k| shine[first + z][k] += sum[k] / all * share * model.top[first + z]);
            }
        }
        self.write(3, &*leds);
        // O fundo passa pela mesma revelação da cena: aqui vai ao contrário, para sair na cor pedida.
        let back = scene.back.map(|c| -(1.0 - linear(c)).max(1e-4).ln() / 1.25);
        let mut view = scene.camera.view(aspect);
        (0..4).for_each(|k| view[0][k] += scene.aside * view[3][k]);
        self.write(0, &FrameData { view, eye: scene.camera.eye(), samples: self.samples as f32, back, glow: 5.0, shine });
    }

    fn step(&self, texel: (f32, f32), first: bool) {
        self.write(4, &[texel.0, texel.1, f32::from(u8::from(first)), 0.0]);
    }

    /// As peças: `glass` escolhe a parte de vidro; `only`, quais entram.
    fn pieces(&self, model: &Model, glass: bool, only: impl Fn(usize) -> bool) {
        for (i, p) in model.pieces.iter().enumerate() {
            let (start, count) = if glass { p.glass } else { p.solid };
            if count > 0 && only(i) {
                unsafe { self.context.DrawIndexed(count, start, 0) };
            }
        }
    }

    fn ready(&self) {
        let c = &self.context;
        unsafe {
            let all = self.constants.clone().map(Some);
            c.VSSetConstantBuffers(0, Some(&all));
            c.PSSetConstantBuffers(0, Some(&all));
            c.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            c.RSSetState(&self.raster);
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        }
    }

    fn load_mesh(&self) {
        let c = &self.context;
        unsafe {
            c.IASetInputLayout(&self.layout);
            let (stride, zero) = (size_of::<Corner>() as u32, 0);
            c.IASetVertexBuffers(0, 1, Some(&Some(self.corners.clone())), Some(&stride), Some(&zero));
            c.IASetIndexBuffer(&self.order, DXGI_FORMAT_R32_UINT, 0);
            c.VSSetShader(&self.solid_vs, None);
        }
    }

    fn cover(&self, to: &Target, with: &ID3D11PixelShader, from: &[Option<ID3D11ShaderResourceView>]) {
        let c = &self.context;
        unsafe {
            // O que vai ser pintado não pode continuar ligado como leitura.
            c.PSSetShaderResources(0, Some(&[None, None, None]));
            c.OMSetRenderTargets(Some(&[Some(to.paint.clone())]), None);
            c.PSSetShaderResources(0, Some(from));
            c.RSSetViewports(Some(&[whole(to.size)]));
            c.PSSetShader(with, None);
            c.Draw(3, 0);
        }
    }

    /// Manda a placa desenhar a cena, sem esperar por ela. `old` é uma imagem já lida, que serve de novo se for do mesmo tamanho.
    pub fn shoot(&mut self, model: &Model, scene: &Scene, size: (u32, u32), old: Option<Shot>) -> Result<Shot> {
        self.canvas(size)?;
        let shot = match old.filter(|s| s.size == size) {
            Some(shot) => shot,
            None => Shot { size, out: texture(&self.device, size, DXGI_FORMAT_R8G8B8A8_UNORM, 1, D3D11_USAGE_STAGING, D3D11_BIND_FLAG(0))? },
        };
        let canvas = &self.canvases[0];
        let c = &self.context;
        self.tell(model, scene, size.0 as f32 / size.1 as f32);
        self.ready();
        self.load_mesh();
        let back = scene.back.map(|c| -(1.0 - linear(c)).max(1e-4).ln() / 1.25);
        unsafe {
            c.PSSetShaderResources(0, Some(&[None, None, None]));
            c.ClearRenderTargetView(&canvas.scene_ms.paint, &[back[0], back[1], back[2], 1.0]);
            c.ClearDepthStencilView(&canvas.depth, D3D11_CLEAR_DEPTH.0, 0.0, 0);
            c.OMSetRenderTargets(Some(&[Some(canvas.scene_ms.paint.clone())]), &canvas.depth);
            c.RSSetViewports(Some(&[whole(size)]));
            c.OMSetBlendState(None, None, u32::MAX);
            c.OMSetDepthStencilState(&self.depth_on, 0);
            c.PSSetShader(&self.solid, None);
        }
        self.pieces(model, false, |i| scene.pieces[i].shown > 0.0);
        unsafe {
            c.OMSetBlendState(&self.blend_glass, None, u32::MAX);
            c.OMSetDepthStencilState(&self.depth_look, 0);
            c.PSSetShader(&self.glass, None);
        }
        // Os vidros, do mais longe para o mais perto.
        let eye = scene.camera.eye();
        let mut panes: Vec<(usize, f32)> = model.pieces.iter().enumerate().filter(|(_, p)| p.glass.1 > 0).map(|(i, p)| (i, far(p, eye))).collect();
        panes.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (i, _) in panes {
            self.pieces(model, true, |p| p == i);
        }

        let marked = scene.pieces.iter().any(|m| m.marked > 0.0);
        unsafe {
            c.OMSetBlendState(None, None, u32::MAX);
            c.OMSetDepthStencilState(&self.depth_off, 0);
            c.ClearRenderTargetView(&canvas.mark_ms.paint, &[0.0; 4]);
            if marked {
                c.OMSetRenderTargets(Some(&[Some(canvas.mark_ms.paint.clone())]), None);
                c.PSSetShader(&self.mask, None);
                self.pieces(model, false, |i| scene.pieces[i].marked > 0.0);
            }
            c.ResolveSubresource(&canvas.mark.texture, 0, &canvas.mark_ms.texture, 0, DXGI_FORMAT_R8_UNORM);
            c.IASetInputLayout(None);
            c.VSSetShader(&self.screen_vs, None);
        }
        let texel = |t: &Target| (1.0 / t.size.0 as f32, 1.0 / t.size.1 as f32);
        self.cover(&canvas.scene, &self.resolve, std::slice::from_ref(&canvas.scene_ms.read));
        let mut from = &canvas.scene;
        for (i, to) in canvas.bloom.iter().enumerate() {
            self.step(texel(from), i == 0);
            self.cover(to, &self.down, std::slice::from_ref(&from.read));
            from = to;
        }
        unsafe { c.OMSetBlendState(&self.blend_add, None, u32::MAX) };
        for pair in canvas.bloom.windows(2).rev() {
            self.step(texel(&pair[1]), false);
            self.cover(&pair[0], &self.up, std::slice::from_ref(&pair[1].read));
        }
        unsafe { c.OMSetBlendState(None, None, u32::MAX) };
        let (x, y) = texel(&canvas.done);
        self.step((x * scene.scale * 1.3, y * scene.scale * 1.3), false);
        self.cover(&canvas.done, &self.last, &[canvas.scene.read.clone(), canvas.bloom[0].read.clone(), canvas.mark.read.clone()]);
        unsafe {
            c.CopyResource(&shot.out, &canvas.done.texture);
            c.Flush();
        }
        Ok(shot)
    }

    /// Entrega os pixels da imagem. Se a placa ainda não terminou, espera por ela.
    pub fn develop(&self, shot: &Shot, out: &mut [[u8; 3]]) -> Result<()> {
        assert_eq!(out.len(), shot.size.0 as usize * shot.size.1 as usize);
        let c = &self.context;
        unsafe {
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            c.Map(&shot.out, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            for (y, row) in out.chunks_exact_mut(shot.size.0 as usize).enumerate() {
                let from = std::slice::from_raw_parts(map.pData.cast::<u8>().add(y * map.RowPitch as usize).cast::<[u8; 4]>(), row.len());
                for (to, [r, g, b, _]) in row.iter_mut().zip(from) {
                    *to = [*r, *g, *b];
                }
            }
            c.Unmap(&shot.out, 0);
        }
        Ok(())
    }

    /// Que peça está no pixel `at` da imagem. Olha também em volta: um tubo fino não pede pontaria.
    pub fn pick(&self, model: &Model, scene: &Scene, size: (u32, u32), at: (f32, f32)) -> Result<Option<usize>> {
        let c = &self.context;
        self.tell(model, scene, size.0 as f32 / size.1 as f32);
        self.ready();
        self.load_mesh();
        let (paint, depth, texture, out) = &self.probe;
        let mut seen = [0u8; PROBE * PROBE];
        unsafe {
            c.PSSetShaderResources(0, Some(&[None, None, None]));
            c.ClearRenderTargetView(paint, &[0.0; 4]);
            c.ClearDepthStencilView(depth, D3D11_CLEAR_DEPTH.0, 0.0, 0);
            c.OMSetRenderTargets(Some(&[Some(paint.clone())]), depth);
            // A imagem inteira deslocada: só o pedaço em volta do mouse cai no cantinho.
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: (PROBE / 2) as f32 - at.0.floor(), TopLeftY: (PROBE / 2) as f32 - at.1.floor(), ..whole(size) }]));
            c.OMSetBlendState(None, None, u32::MAX);
            c.OMSetDepthStencilState(&self.depth_on, 0);
            c.PSSetShader(&self.name, None);
            self.pieces(model, false, |i| scene.pieces[i].shown >= 0.5);
            c.CopyResource(out, texture);
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            c.Map(out, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            for y in 0..PROBE {
                std::ptr::copy_nonoverlapping(map.pData.cast::<u8>().add(y * map.RowPitch as usize), seen[y * PROBE..].as_mut_ptr(), PROBE);
            }
            c.Unmap(out, 0);
        }
        // O do meio conta mais. A faixa é um fio: basta passar perto dela.
        let strip = model.pieces.iter().position(|p| p.name == "faixa").map_or(0, |i| i + 1);
        let mut votes = [0u32; 256];
        for (i, id) in seen.iter().enumerate() {
            let away = (i % PROBE).abs_diff(PROBE / 2).max((i / PROBE).abs_diff(PROBE / 2));
            votes[usize::from(*id)] += if usize::from(*id) == strip { 100 } else { [24, 3, 1, 0, 0][away] };
        }
        votes[0] = 0;
        let (best, count) = votes.iter().enumerate().max_by_key(|(_, v)| **v).expect("256 votos");
        Ok((*count > 0).then(|| best - 1))
    }
}

fn whole(size: (u32, u32)) -> D3D11_VIEWPORT {
    D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: size.0 as f32, Height: size.1 as f32, MinDepth: 0.0, MaxDepth: 1.0 }
}

fn linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn far(p: &Piece, eye: [f32; 3]) -> f32 {
    (0..3).map(|i| ((p.low[i] + p.high[i]) / 2.0 - eye[i]).powi(2)).sum()
}

/// As ventoinhas não ficam todas na mesma posição, e as da placa de vídeo giram mais depressa.
fn spin_of(name: &str, spin: f32) -> f32 {
    let odd = name.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))) % 97;
    let pace = if name.contains("placa") { 1.5 } else { 1.0 };
    (spin * pace + odd as f32 / 97.0).fract()
}

/// O eixo das dobradiças da porta, em x e y, e a largura dela.
const HINGE: [f32; 2] = [-239.7, -110.0];
const DOOR: f32 = 424.0;
/// Quantos graus ela abre: bem aberta, para sobrar vista até de lado.
const OPEN: f32 = 128.0;

/// A porta, aberta em `door`, está entre o olho e o que ele olha.
pub fn door_blocks(camera: &Camera, door: f32) -> bool {
    let (eye, to) = (camera.eye(), camera.target);
    let (s, c) = (-(door * OPEN).to_radians()).sin_cos();
    // No plano do chão: o caminho do olhar contra a linha da porta, com uma folga na ponta dela.
    let (look, from) = ([to[0] - eye[0], to[1] - eye[1]], [HINGE[0] - eye[0], HINGE[1] - eye[1]]);
    let cross = |a: [f32; 2], b: [f32; 2]| a[0] * b[1] - a[1] * b[0];
    let side = cross(look, [c, s]);
    if side.abs() < 1e-3 {
        return false;
    }
    let (along, across) = (cross(from, [c, s]) / side, cross(from, look) / side);
    (0.0..1.0).contains(&along) && (0.0..DOOR + 60.0).contains(&across)
}

/// O meio do processador.
const CHIP: [f32; 3] = [-106.2, 65.0, 331.0];
const CHIP_SIDE: f32 = 40.0;

/// O eixo da alavanca do soquete, em x e y, e quantos graus ela levanta.
const LEVER: [f32; 2] = [-78.7, 66.9];
const RAISED: f32 = 98.0;

fn placed(piece: &Piece, turn: f32, door: f32, seat: Seat) -> [[f32; 4]; 3] {
    let m = piece.place;
    if turn != 0.0 {
        let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
        return m.map(|r| [r[0] * c + r[1] * s, r[1] * c - r[0] * s, r[2], r[3]]);
    }
    if piece.name == "porta" && door > 0.0 {
        let (s, c) = (-(door * OPEN).to_radians()).sin_cos();
        let [x, y] = HINGE;
        return [[c, -s, 0.0, x - c * x + s * y], [s, c, 0.0, y - s * x - c * y], [0.0, 0.0, 1.0, 0.0]];
    }
    if piece.name == "alavanca" && seat.lever > 0.0 {
        let (s, c) = (seat.lever * RAISED).to_radians().sin_cos();
        let [x, y] = LEVER;
        return [[c, -s, 0.0, x - c * x + s * y], [s, c, 0.0, y - s * x - c * y], [0.0, 0.0, 1.0, 0.0]];
    }
    // O processador solta uma beirada, depois a outra, vem reto para a frente e gira no plano da placa até ficar em pé.
    if piece.name == "processador" && seat != Seat::default() {
        let (s, c) = (seat.turn * std::f32::consts::FRAC_PI_2).sin_cos();
        let d = ((seat.front - seat.back) / CHIP_SIDE).clamp(-1.0, 1.0);
        let e = (1.0 - d * d).sqrt();
        let [x, y, z] = CHIP;
        // Primeiro a volta no plano da placa, depois a inclinação, em torno do eixo em pé que passa pelo meio dele.
        let turned = [[e * c, d, -e * s], [-d * c, e, d * s], [s, 0.0, c]];
        let to = [x, y - (seat.front + seat.back) / 2.0, z];
        return std::array::from_fn(|i| {
            let r = turned[i];
            [r[0], r[1], r[2], to[i] - r[0] * x - r[1] * y - r[2] * z]
        });
    }
    m
}
