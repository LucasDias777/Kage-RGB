//! A luz das placas de vídeo PNY da série 40, pelo canal I2C que o driver da NVIDIA oferece. Não precisa de administrador.
//!
//! Só a cor sai daqui. O registrador 0x03, que grava o efeito na memória do chip, não existe neste programa de propósito.

use std::ffi::c_void;
use std::time::{Duration, Instant};
use std::{mem, ptr};

use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};

const VENDOR: u32 = 0x196E;
const ADDRESS: u8 = 0x60;
/// O canal interno da placa em que as fabricantes penduram a luz.
const PORT: u8 = 1;
/// 100 kHz, dito com todas as letras: na velocidade padrão, o driver recusa o pedido.
const SPEED: u32 = 4;
const LIGHT: u8 = 0x02;
const WHO: u8 = 0x81;
/// Cor parada numa zona.
const STILL: u8 = 6;
/// Depois de um pedido recusado, o canal fica mudo por uns 2 segundos.
const REST: Duration = Duration::from_millis(2_500);

#[repr(C)]
struct Request {
    version: u32,
    display: u32,
    monitor: u8,
    address: u8,
    register: *mut u8,
    register_size: u32,
    data: *mut u8,
    size: u32,
    old_speed: u32,
    speed: u32,
    port: u8,
    port_set: u32,
}

type Transfer = unsafe extern "C" fn(*mut c_void, *mut Request, *mut u32) -> i32;

pub struct Card {
    gpu: *mut c_void,
    write: Transfer,
    /// Quantas zonas de luz a placa tem.
    pub zones: usize,
    shown: Vec<Option<[u8; 3]>>,
    rest: Option<Instant>,
}

unsafe impl Send for Card {}

fn ask(call: Transfer, gpu: *mut c_void, mut register: u8, data: &mut [u8]) -> bool {
    let mut request = Request {
        version: size_of::<Request>() as u32 | 3 << 16,
        display: 0,
        monitor: 0,
        address: ADDRESS << 1,
        register: &mut register,
        register_size: 1,
        data: data.as_mut_ptr(),
        size: data.len() as u32,
        old_speed: 0xFFFF,
        speed: SPEED,
        port: PORT,
        port_set: 1,
    };
    let mut flags = [0u32; 2];
    unsafe { call(gpu, &mut request, flags.as_mut_ptr()) == 0 }
}

/// Quantas zonas tem cada controlador que se conhece, pelo nome que ele dá.
fn zones(answer: [u8; 8]) -> Option<usize> {
    match [answer[4], answer[5]] {
        [0x40, 0x90] => Some(3),
        _ => None,
    }
}

impl Card {
    /// Acha a placa e confirma que quem está no endereço é mesmo o controlador de luz dela. Sem isso, nada é escrito.
    pub fn open() -> Option<Card> {
        unsafe {
            let name: Vec<u16> = "nvapi64.dll\0".encode_utf16().collect();
            let library = LoadLibraryExW(name.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            if library.is_null() {
                return None;
            }
            let find: unsafe extern "C" fn(u32) -> *const c_void = mem::transmute(GetProcAddress(library, c"nvapi_QueryInterface".as_ptr().cast())?);
            let get = |id: u32| Some(find(id)).filter(|f| !f.is_null());
            let start: unsafe extern "C" fn() -> i32 = mem::transmute(get(0x0150_E828)?);
            let list: unsafe extern "C" fn(*mut *mut c_void, *mut u32) -> i32 = mem::transmute(get(0xE5AC_921F)?);
            type Numbers = unsafe extern "C" fn(*mut c_void, *mut u32, *mut u32, *mut u32, *mut u32) -> i32;
            let numbers: Numbers = mem::transmute(get(0x2DDF_B66E)?);
            let write: Transfer = mem::transmute(get(0x283A_C65A)?);
            let read: Transfer = mem::transmute(get(0x4D7B_0709)?);
            let (mut gpus, mut count) = ([ptr::null_mut(); 64], 0);
            if start() != 0 || list(gpus.as_mut_ptr(), &mut count) != 0 {
                return None;
            }
            gpus[..(count as usize).min(64)].iter().find_map(|gpu| {
                let (mut device, mut board, mut revision, mut other) = (0, 0, 0, 0);
                if numbers(*gpu, &mut device, &mut board, &mut revision, &mut other) != 0 || board & 0xFFFF != VENDOR {
                    return None;
                }
                let mut answer = [0u8; 8];
                // A pergunta e a resposta têm que vir coladas: com um intervalo, o chip se cala.
                if !(ask(write, *gpu, WHO, &mut [0; 7]) && ask(read, *gpu, WHO, &mut answer)) {
                    return None;
                }
                let zones = zones(answer)?;
                Some(Card { gpu: *gpu, write, zones, shown: vec![None; zones], rest: None })
            })
        }
    }

    /// Pinta as zonas que mudaram. `false`: o canal recusou, e as cores vão de novo depois de um descanso.
    pub fn paint(&mut self, colors: &[[u8; 3]]) -> bool {
        if self.rest.is_some_and(|until| Instant::now() < until) {
            return false;
        }
        self.rest = None;
        for (zone, color) in colors.iter().enumerate().take(self.zones) {
            // Uma diferença que não se vê não vale um pedido; a conta é sempre contra o que a placa mostra.
            let same = |old: [u8; 3]| old == *color || old.iter().zip(color).all(|(a, b)| a.abs_diff(*b) < 3 && *b > 24);
            if self.shown[zone].is_some_and(same) {
                continue;
            }
            let [r, g, b] = *color;
            if !ask(self.write, self.gpu, LIGHT, &mut [STILL, 255, zone as u8, 0, r, g, b]) {
                self.rest = Some(Instant::now() + REST);
                self.forget();
                return false;
            }
            self.shown[zone] = Some(*color);
        }
        true
    }

    /// O próximo quadro vai inteiro.
    pub fn forget(&mut self) {
        self.shown.fill(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_pedido_tem_o_formato_do_driver() {
        assert_eq!(size_of::<Request>(), 0x40);
        assert_eq!(mem::offset_of!(Request, register), 0x10);
        assert_eq!(mem::offset_of!(Request, data), 0x20);
        assert_eq!(mem::offset_of!(Request, speed), 0x30);
        assert_eq!(mem::offset_of!(Request, port), 0x34);
        assert_eq!(mem::offset_of!(Request, port_set), 0x38);
    }

    #[test]
    fn so_o_controlador_conhecido_e_aceito() {
        assert_eq!(zones([0x81, 0, 0, 0, 0x40, 0x90, 0, 2]), Some(3));
        for other in [[0; 8], [0xFF; 8], [0x81, 0, 0, 0, 0x40, 0x70, 0, 2]] {
            assert_eq!(zones(other), None);
        }
    }

    #[test]
    fn nada_grava_na_memoria_do_chip() {
        assert_ne!(LIGHT, 0x03);
        assert_ne!(WHO, 0x03);
    }
}
