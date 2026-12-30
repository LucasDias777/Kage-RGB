//! O que o PC está fazendo: o volume do som, o uso do processador e a temperatura e o uso da placa de vídeo. Só leitura, sem administrador.
//!
//! Nada é gravado nem escutado: do som, só se lê o ponteiro do medidor que o Windows já mantém.

use std::ffi::c_void;
use std::time::{Duration, Instant};
use std::{mem, ptr};

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::GetSystemTimes;
use windows_sys::core::{GUID, HRESULT};

/// A hora do relógio do PC, de 0 a 23.
pub fn hour() -> u8 {
    unsafe {
        let mut time = mem::zeroed();
        GetLocalTime(&mut time);
        time.wHour as u8
    }
}

/// Um objeto do Windows (COM): o primeiro campo aponta para a tabela de funções dele.
struct Object(*mut *const *const c_void);

impl Object {
    unsafe fn slot(&self, at: usize) -> *const c_void {
        unsafe { *(*self.0).add(at) }
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        // IUnknown::Release
        unsafe { mem::transmute::<*const c_void, unsafe extern "system" fn(*mut c_void) -> u32>(self.slot(2))(self.0.cast()) };
    }
}

const ENUMERATOR: GUID = GUID::from_u128(0xBCDE0395_E52F_467C_8E3D_C4579291692E);
const I_ENUMERATOR: GUID = GUID::from_u128(0xA95664D2_9614_4F35_A746_DE8DB63617E6);
const I_METER: GUID = GUID::from_u128(0xC02216F6_8C67_4B5B_9D00_D008E73E0064);

/// O medidor de volume da saída de som padrão.
struct Meter(Object);

impl Meter {
    fn open() -> Option<Meter> {
        unsafe {
            CoInitializeEx(ptr::null(), COINIT_MULTITHREADED as u32);
            let mut found = ptr::null_mut();
            if CoCreateInstance(&ENUMERATOR, ptr::null_mut(), CLSCTX_ALL, &I_ENUMERATOR, &mut found) < 0 {
                return None;
            }
            let list = Object(found.cast());
            type Default = unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> HRESULT;
            let mut device = ptr::null_mut();
            // GetDefaultAudioEndpoint(saída, multimídia)
            if mem::transmute::<*const c_void, Default>(list.slot(4))(list.0.cast(), 0, 1, &mut device) < 0 {
                return None;
            }
            let device = Object(device.cast());
            type Activate = unsafe extern "system" fn(*mut c_void, *const GUID, u32, *const c_void, *mut *mut c_void) -> HRESULT;
            let mut meter = ptr::null_mut();
            if mem::transmute::<*const c_void, Activate>(device.slot(3))(device.0.cast(), &I_METER, CLSCTX_ALL, ptr::null(), &mut meter) < 0 {
                return None;
            }
            Some(Meter(Object(meter.cast())))
        }
    }

    fn peak(&self) -> Option<f32> {
        type Peak = unsafe extern "system" fn(*mut c_void, *mut f32) -> HRESULT;
        let mut value = 0.0;
        let done = unsafe { mem::transmute::<*const c_void, Peak>(self.0.slot(3))(self.0.0.cast(), &mut value) };
        (done >= 0).then_some(value.clamp(0.0, 1.0))
    }
}

/// O volume já pronto para virar luz: sobe na hora, desce macio, e se ajusta a música baixa ou alta.
#[derive(Default)]
pub struct Sound {
    meter: Option<Meter>,
    opened: Option<Instant>,
    level: f32,
    /// O pico recente, que vale como "cheio".
    loud: f32,
}

/// A saída de som padrão pode mudar (fone ligado no meio da música).
const REOPEN: Duration = Duration::from_secs(4);

impl Sound {
    /// O volume agora, de 0 a 1. `step` é o tempo desde a última chamada, em segundos.
    pub fn level(&mut self, step: f32) -> f32 {
        if self.opened.is_none_or(|at| at.elapsed() > REOPEN) {
            self.opened = Some(Instant::now());
            self.meter = Meter::open();
        }
        let peak = self.meter.as_ref().and_then(Meter::peak).unwrap_or(0.0);
        self.follow(peak, step)
    }

    fn follow(&mut self, peak: f32, step: f32) -> f32 {
        // O "cheio" cede devagar, uns 12% por segundo, e nunca abaixo de um sussurro: silêncio não vira luz.
        self.loud = (self.loud * (1.0 - 0.12 * step)).max(peak).max(0.02);
        let now = ((peak / self.loud - 0.12) / 0.88).max(0.0).powf(1.4);
        let quiet = peak < 0.002;
        let speed = if now > self.level { 30.0 } else { 6.0 };
        self.level += (if quiet { 0.0 } else { now } - self.level) * (1.0 - (-speed * step).exp());
        self.level.clamp(0.0, 1.0)
    }
}

/// O uso do processador, alisado.
#[derive(Default)]
pub struct Processor {
    last: (u64, u64),
    asked: Option<Instant>,
    shown: f32,
    real: f32,
}

impl Processor {
    pub fn load(&mut self, step: f32) -> f32 {
        if self.asked.is_none_or(|at| at.elapsed() > Duration::from_millis(500)) {
            self.asked = Some(Instant::now());
            let mut t: [FILETIME; 3] = unsafe { mem::zeroed() };
            let [idle, kernel, user] = &mut t;
            if unsafe { GetSystemTimes(idle, kernel, user) } != 0 {
                let [idle, kernel, user] = t.map(|f| u64::from(f.dwHighDateTime) << 32 | u64::from(f.dwLowDateTime));
                // O tempo do kernel já conta o parado.
                let (all, rest) = (kernel + user, idle);
                let (da, dr) = (all.saturating_sub(self.last.0), rest.saturating_sub(self.last.1));
                if self.last.0 != 0 && da > 0 {
                    self.real = 1.0 - dr as f32 / da as f32;
                }
                self.last = (all, rest);
            }
        }
        self.shown += (self.real - self.shown) * (1.0 - (-2.0 * step).exp());
        self.shown
    }
}

/// Um número da placa de vídeo, perguntado de vez em quando e alisado.
#[derive(Default)]
struct Dial {
    asked: Option<Instant>,
    shown: Option<f32>,
    real: f32,
}

impl Dial {
    /// `quick` é quanto da diferença some por segundo.
    fn read(&mut self, every: Duration, quick: f32, step: f32, ask: impl FnOnce() -> Option<f32>) -> f32 {
        if self.asked.is_none_or(|at| at.elapsed() > every) {
            self.asked = Some(Instant::now());
            self.real = ask().unwrap_or(self.real);
        }
        let shown = self.shown.get_or_insert(self.real);
        *shown += (self.real - *shown) * (1.0 - (-quick * step).exp());
        *shown
    }
}

/// A temperatura e o uso da placa de vídeo NVIDIA, pela biblioteca que vem com o driver.
#[derive(Default)]
pub struct Graphics {
    /// `None` por dentro: não há placa NVIDIA.
    source: Option<Option<Nvidia>>,
    heat: Dial,
    load: Dial,
}

type ReadHeat = unsafe extern "C" fn(*mut c_void, i32, *mut u32) -> i32;
/// Escreve dois números de 0 a 100: o uso da placa e o da memória dela.
type ReadLoad = unsafe extern "C" fn(*mut c_void, *mut [u32; 2]) -> i32;

#[derive(Clone, Copy)]
struct Nvidia {
    card: *mut c_void,
    heat: ReadHeat,
    load: ReadLoad,
}

fn nvml() -> Option<Nvidia> {
    unsafe {
        let name: Vec<u16> = "nvml.dll\0".encode_utf16().collect();
        let library = LoadLibraryExW(name.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        if library.is_null() {
            return None;
        }
        let init: unsafe extern "C" fn() -> i32 = mem::transmute(GetProcAddress(library, c"nvmlInit_v2".as_ptr().cast())?);
        let first: unsafe extern "C" fn(u32, *mut *mut c_void) -> i32 = mem::transmute(GetProcAddress(library, c"nvmlDeviceGetHandleByIndex_v2".as_ptr().cast())?);
        let heat: ReadHeat = mem::transmute(GetProcAddress(library, c"nvmlDeviceGetTemperature".as_ptr().cast())?);
        let load: ReadLoad = mem::transmute(GetProcAddress(library, c"nvmlDeviceGetUtilizationRates".as_ptr().cast())?);
        let mut card = ptr::null_mut();
        (init() == 0 && first(0, &mut card) == 0).then_some(Nvidia { card, heat, load })
    }
}

impl Graphics {
    /// Em graus.
    pub fn heat(&mut self, step: f32) -> f32 {
        let source = &mut self.source;
        self.heat.read(Duration::from_secs(1), 1.0, step, || {
            let it = (*source.get_or_insert_with(nvml))?;
            let mut value = 0;
            (unsafe { (it.heat)(it.card, 0, &mut value) } == 0).then_some(value as f32)
        })
    }

    /// De 0 a 1.
    pub fn load(&mut self, step: f32) -> f32 {
        let source = &mut self.source;
        self.load.read(Duration::from_millis(500), 2.0, step, || {
            let it = (*source.get_or_insert_with(nvml))?;
            let mut value = [0; 2];
            (unsafe { (it.load)(it.card, &mut value) } == 0).then_some(value[0].min(100) as f32 / 100.0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_som_sobe_rapido_desce_macio_e_o_silencio_apaga() {
        let mut s = Sound::default();
        for _ in 0..12 {
            s.follow(0.3, 1.0 / 60.0);
        }
        assert!(s.level > 0.9, "{}", s.level);
        s.follow(0.0, 1.0 / 60.0);
        assert!(s.level > 0.7);
        for _ in 0..120 {
            s.follow(0.0, 1.0 / 60.0);
        }
        assert!(s.level < 0.01);
        // Música baixa também acende, porque o "cheio" acompanha.
        for _ in 0..1200 {
            s.follow(0.05, 1.0 / 60.0);
        }
        assert!(s.level > 0.5, "{}", s.level);
    }

    #[test]
    fn os_medidores_deste_pc_respondem_dentro_da_faixa() {
        let (mut s, mut p, mut g) = (Sound::default(), Processor::default(), Graphics::default());
        for _ in 0..3 {
            assert!((0.0..=1.0).contains(&s.level(0.1)));
            assert!((0.0..=1.0).contains(&p.load(0.1)));
            assert!((0.0..=120.0).contains(&g.heat(0.1)) && (0.0..=1.0).contains(&g.load(0.1)));
            std::thread::sleep(Duration::from_millis(520));
        }
        println!("processador {:.2}, placa de vídeo {:.0} graus e uso {:.2}, medidor de som aberto: {}", p.shown, g.heat.real, g.load.real, s.meter.is_some());
    }
}
