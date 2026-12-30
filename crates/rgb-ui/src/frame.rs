//! A moldura da janela, no lugar da do Windows, e onde ela abre: do jeito que ficou por último.

use std::cell::Cell;
use std::ptr;
use std::time::{Duration, Instant};

use rgb_core::WindowPlace;
use slint::winit_030::WinitWindowAccessor;
use slint::winit_030::winit::platform::windows::WindowExtWindows;
use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::winit_030::winit::window::ResizeDirection;
use slint::{PhysicalPosition, PhysicalSize};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromRect};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, IsZoomed};

/// O tamanho de fábrica, em pontos.
pub const SIZE: (f32, f32) = (1280.0, 800.0);
/// Intervalo padrão do Windows para dois cliques.
const DOUBLE_CLICK: Duration = Duration::from_millis(500);

thread_local! {
    static LAST_PRESS: Cell<Option<Instant>> = const { Cell::new(None) };
}

fn hwnd(window: &slint::Window) -> Option<HWND> {
    window
        .with_winit_window(|w| match w.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND),
            _ => None,
        })
        .flatten()
}

/// Pelo Windows: o do Slint só muda depois do aviso de tamanho.
pub fn is_maximized(window: &slint::Window) -> bool {
    hwnd(window).is_some_and(|h| unsafe { IsZoomed(h) } != 0)
}

/// Sem a moldura do Windows, a janela perde a sombra.
pub fn add_shadow(window: &slint::Window) {
    window.with_winit_window(|w| w.set_undecorated_shadow(true));
}

/// Aperto na barra de cima: arrasta a janela, e o Windows cuida de encaixar nas bordas. O segundo aperto seguido maximiza.
pub fn press(window: &slint::Window) {
    let now = Instant::now();
    if LAST_PRESS.take().is_some_and(|before| now.duration_since(before) < DOUBLE_CLICK) {
        return toggle(window);
    }
    LAST_PRESS.set(Some(now));
    window.with_winit_window(|w| drop(w.drag_window()));
}

pub fn toggle(window: &slint::Window) {
    window.set_maximized(!is_maximized(window));
}

/// Borda apertada: esquerda, direita, cima, baixo e os quatro cantos.
pub fn resize(window: &slint::Window, edge: i32) {
    use ResizeDirection::{East, North, NorthEast, NorthWest, South, SouthEast, SouthWest, West};
    let edges = [West, East, North, South, NorthWest, NorthEast, SouthWest, SouthEast];
    window.with_winit_window(|w| drop(w.drag_resize_window(edges[edge as usize % 8])));
}

/// Como a janela está agora. Maximizada, o tamanho de antes continua guardado para quando ela for restaurada.
pub fn place(window: &slint::Window, before: Option<WindowPlace>) -> Option<WindowPlace> {
    if unsafe { IsIconic(hwnd(window)?) } != 0 {
        return None;
    }
    if is_maximized(window) {
        return Some(WindowPlace { maximized: true, ..before.unwrap_or_default() });
    }
    let (at, size, scale) = (window.position(), window.size(), window.scale_factor());
    Some(WindowPlace { x: at.x, y: at.y, width: size.width as f32 / scale, height: size.height as f32 / scale, maximized: false })
}

/// A área útil e a escala do monitor em que este retângulo está, ou do mais perto.
fn monitor(rect: Option<RECT>) -> Option<(RECT, f32)> {
    unsafe {
        let zero = RECT { left: 0, top: 0, right: 1, bottom: 1 };
        let handle = MonitorFromRect(&rect.unwrap_or(zero), if rect.is_some() { MONITOR_DEFAULTTONEAREST } else { MONITOR_DEFAULTTOPRIMARY });
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
        if GetMonitorInfoW(handle, &mut info) == 0 {
            return None;
        }
        let (mut x, mut y) = (96, 96);
        GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        Some((info.rcWork, x.max(96) as f32 / 96.0))
    }
}

fn middle((w, h): (i32, i32), work: RECT) -> (i32, i32) {
    (work.left + (work.right - work.left - w) / 2, work.top + (work.bottom - work.top - h) / 2)
}

/// O canto e o tamanho em pixels. Fora da tela, porque um monitor saiu ou a resolução mudou, a janela vem para dentro.
fn fit(place: Option<WindowPlace>, center: bool, work: RECT, scale: f32) -> (i32, i32, i32, i32) {
    let sized = place.filter(|p| p.width >= 1.0 && p.height >= 1.0);
    let (width, height) = sized.map_or(SIZE, |p| (p.width, p.height));
    let w = ((width * scale).round() as i32).min(work.right - work.left);
    let h = ((height * scale).round() as i32).min(work.bottom - work.top);
    let (x, y) = match sized {
        Some(p) if !center => (p.x.clamp(work.left, work.right - w), p.y.clamp(work.top, work.bottom - h)),
        _ => middle((w, h), work),
    };
    (x, y, w, h)
}

/// Prepara a janela antes de ela aparecer.
pub fn restore(window: &slint::Window, place: Option<WindowPlace>, center: bool) {
    let near = place.filter(|p| p.width >= 1.0).map(|p| RECT { left: p.x, top: p.y, right: p.x + p.width as i32, bottom: p.y + p.height as i32 });
    if let Some((work, scale)) = monitor(near) {
        let (x, y, w, h) = fit(place, center, work, scale);
        window.set_size(PhysicalSize::new(w as u32, h as u32));
        window.set_position(PhysicalPosition::new(x, y));
    }
    if place.is_some_and(|p| p.maximized) {
        window.set_maximized(true);
    }
}

/// Leva a janela para o meio do monitor em que está; `original` também devolve o tamanho de fábrica.
pub fn recenter(window: &slint::Window, original: bool) {
    if original {
        window.set_maximized(false);
    } else if is_maximized(window) {
        return;
    }
    let (at, size) = (window.position(), window.size());
    let here = RECT { left: at.x, top: at.y, right: at.x + size.width as i32, bottom: at.y + size.height as i32 };
    if let Some((work, scale)) = monitor(Some(here)) {
        let kept = WindowPlace { width: size.width as f32 / scale, height: size.height as f32 / scale, ..WindowPlace::default() };
        let (x, y, w, h) = fit((!original).then_some(kept), true, work, scale);
        window.set_size(PhysicalSize::new(w as u32, h as u32));
        window.set_position(PhysicalPosition::new(x, y));
    }
}

/// Abre a pasta no Explorer.
pub fn open_folder(path: &std::path::Path) {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(ptr::null_mut(), wide("open").as_ptr(), wide(&path.to_string_lossy()).as_ptr(), ptr::null(), ptr::null(), 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };

    #[test]
    fn a_janela_abre_onde_ficou_e_nunca_fora_da_tela() {
        let place = |x, y, width, height| Some(WindowPlace { x, y, width, height, maximized: false });
        assert_eq!(fit(place(100, 80, 1300.0, 700.0), false, WORK, 1.0), (100, 80, 1300, 700));
        // O monitor da direita foi desligado.
        assert_eq!(fit(place(3000, 80, 1300.0, 700.0), false, WORK, 1.0), (620, 80, 1300, 700));
        // Resolução menor que a janela.
        assert_eq!(fit(place(-50, -90, 4000.0, 3000.0), false, WORK, 1.0), (0, 0, 1920, 1040));
        assert_eq!(fit(place(100, 80, 1300.0, 700.0), true, WORK, 1.0), (310, 170, 1300, 700));
        assert_eq!(fit(None, false, WORK, 1.0), (320, 120, 1280, 800));
        assert_eq!(fit(Some(WindowPlace { maximized: true, ..WindowPlace::default() }), false, WORK, 1.25), (160, 20, 1600, 1000));
    }
}
