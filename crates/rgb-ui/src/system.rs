//! O que a janela pede ao Windows: achar o motor, abrir com o PC, saber de outro programa de luz.

use std::{mem, ptr};

use rgb_core::state::ENGINE_CLASS;
use windows_sys::Win32::Foundation::{CloseHandle, HWND, INVALID_HANDLE_VALUE, POINT, RECT};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{INFINITE, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHDefExtractIconW, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GA_ROOT, GWL_EXSTYLE, GWL_STYLE, GetAncestor, GetForegroundWindow, GetWindowLongW, GetWindowRect, ICON_BIG, ICON_SMALL, IsIconic, PostMessageW,
    SW_HIDE, SendMessageW, WM_CLOSE, WM_SETICON, WS_CAPTION, WS_EX_LAYERED, WindowFromPoint,
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "Kage RGB";
/// Onde o Windows guarda o modo claro ou escuro dos aplicativos.
const COLORS: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
/// Programas que mandam no mesmo controlador: com dois ao mesmo tempo, a luz pisca entre um e outro.
const RIVALS: [(&str, &str); 4] = [("rgbfusion.exe", "RGB Fusion"), ("selledv2.exe", "RGB Fusion"), ("openrgb.exe", "OpenRGB"), ("signalrgb.exe", "SignalRGB")];

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Com a pasta de dados trocada (`KAGE_RGB_HOME`), é um ensaio: a janela abre ao lado da de verdade, com outro título, e não fala
/// com o motor nem mexe no início com o Windows.
pub fn rehearsal() -> bool {
    std::env::var_os("KAGE_RGB_HOME").is_some()
}

pub fn title() -> &'static str {
    if rehearsal() { "Kage RGB (ensaio)" } else { "Kage RGB" }
}

pub fn window() -> HWND {
    unsafe { FindWindowW(wide("Window Class").as_ptr(), wide(title()).as_ptr()) }
}

/// Ninguém está vendo a janela: ela está minimizada ou, se `covered`, outras a cobrem inteira. Uns cem pontos espalhados respondem.
pub fn unseen(window: HWND, covered: bool) -> bool {
    const GRID: (i32, i32) = (12, 9);
    let mut r = RECT::default();
    unsafe {
        if IsIconic(window) != 0 {
            return true;
        }
        if !covered || GetWindowRect(window, &mut r) == 0 {
            return false;
        }
        // Quem tapa é uma janela comum, de moldura, ou a que está na frente, como um jogo em tela cheia. Os painéis invisíveis do
        // tamanho da tela, como o da NVIDIA, também respondem pelo ponto, e por causa deles esta pararia à vista de todos.
        let solid = |w: HWND| {
            let (style, extra) = (GetWindowLongW(w, GWL_STYLE) as u32, GetWindowLongW(w, GWL_EXSTYLE) as u32);
            extra & WS_EX_LAYERED == 0 && (style & WS_CAPTION == WS_CAPTION || w == GetForegroundWindow())
        };
        let spread = |low: i32, high: i32, i: i32, n: i32| low + 8 + (high - low - 16) * i / (n - 1);
        (0..GRID.0 * GRID.1).all(|i| {
            let at = POINT { x: spread(r.left, r.right, i % GRID.0, GRID.0), y: spread(r.top, r.bottom, i / GRID.0, GRID.1) };
            let top = GetAncestor(WindowFromPoint(at), GA_ROOT);
            // Sem janela nenhuma, o ponto está fora dos monitores.
            top.is_null() || top != window && solid(top)
        })
    }
}

/// O ícone da janela no tamanho exato da barra de tarefas e da barra de título: com um só, grande, o Windows o encolhe serrilhado.
pub fn use_icon(scale: f32) {
    let (window, Ok(exe)) = (window(), std::env::current_exe()) else { return };
    let size = |points: f32| (points * scale).round() as u32;
    let (mut big, mut small) = (ptr::null_mut(), ptr::null_mut());
    unsafe {
        if SHDefExtractIconW(wide(&exe.to_string_lossy()).as_ptr(), 0, 0, &mut big, &mut small, size(16.0) << 16 | size(24.0)) == 0 {
            SendMessageW(window, WM_SETICON, ICON_BIG as usize, big as isize);
            SendMessageW(window, WM_SETICON, ICON_SMALL as usize, small as isize);
        }
    }
}

/// Instala o ajudante da memória, com o "Sim" do Windows. Espera terminar: chamar fora da thread da janela.
pub fn install_memory() -> bool {
    let Some(program) = std::env::current_exe().ok().map(|e| e.with_file_name(rgb_core::memory::PROGRAM)) else { return false };
    let (verb, file, arguments) = (wide("runas"), wide(&program.to_string_lossy()), wide("install"));
    unsafe {
        let mut ask = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            hwnd: window(),
            lpVerb: verb.as_ptr(),
            lpFile: file.as_ptr(),
            lpParameters: arguments.as_ptr(),
            nShow: SW_HIDE,
            ..mem::zeroed()
        };
        if ShellExecuteExW(&mut ask) == 0 || ask.hProcess.is_null() {
            return false;
        }
        WaitForSingleObject(ask.hProcess, INFINITE);
        CloseHandle(ask.hProcess);
        true
    }
}

fn engine() -> HWND {
    unsafe { FindWindowW(wide(ENGINE_CLASS).as_ptr(), ptr::null()) }
}

pub fn tell(message: u32, value: usize) {
    tell_both(message, value, 0);
}

/// Uma mensagem com dois números.
pub fn tell_both(message: u32, value: usize, more: isize) {
    let engine = engine();
    if !engine.is_null() && !rehearsal() {
        unsafe { PostMessageW(engine, message, value, more) };
    }
}

pub fn running() -> bool {
    !engine().is_null()
}

/// Fecha o motor com educação e abre outro. Espera: chamar fora da thread da janela.
pub fn restart_engine() {
    tell(WM_CLOSE, 0);
    for _ in 0..50 {
        if !running() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    start_engine();
}

fn engine_path() -> Option<std::path::PathBuf> {
    Some(std::env::current_exe().ok()?.with_file_name("kage-rgb-engine.exe"))
}

pub fn start_engine() {
    if engine().is_null() && !rehearsal() {
        if let Some(path) = engine_path() {
            let _ = std::process::Command::new(path).spawn();
        }
    }
}

pub fn autostart() -> bool {
    let mut size = 0;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(RUN).as_ptr(), wide(RUN_NAME).as_ptr(), RRF_RT_REG_SZ, ptr::null_mut(), ptr::null_mut(), &mut size) == 0 }
}

pub fn set_autostart(on: bool) {
    let (key, name) = (wide(RUN), wide(RUN_NAME));
    unsafe {
        if !on {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr());
        } else if let Some(path) = engine_path() {
            let value = wide(&format!("\"{}\"", path.display()));
            RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, value.as_ptr().cast(), (value.len() * 2) as u32);
        }
    }
}

/// O Windows pede aplicativos escuros. Sem a resposta dele, vale o claro, como no próprio Windows.
pub fn windows_dark() -> bool {
    let (mut light, mut size) = (1u32, size_of::<u32>() as u32);
    let got = unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(COLORS).as_ptr(), wide("AppsUseLightTheme").as_ptr(), RRF_RT_REG_DWORD, ptr::null_mut(), (&raw mut light).cast(), &mut size) };
    got == 0 && light == 0
}

/// O programa mudou de pasta: o início com o Windows aponta para o motor daqui.
pub fn mend_autostart() {
    if autostart() && !rehearsal() {
        set_autostart(true);
    }
}

/// O nome de outro programa de luz aberto agora.
pub fn rival() -> Option<&'static str> {
    unsafe {
        let list = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if list == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut item = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..mem::zeroed() };
        let mut found = None;
        let mut more = Process32FirstW(list, &mut item);
        while more != 0 && found.is_none() {
            let end = item.szExeFile.iter().position(|c| *c == 0).unwrap_or(item.szExeFile.len());
            let name = String::from_utf16_lossy(&item.szExeFile[..end]).to_lowercase();
            found = RIVALS.iter().find(|(exe, _)| *exe == name).map(|(_, shown)| *shown);
            more = Process32NextW(list, &mut item);
        }
        CloseHandle(list);
        found
    }
}

/// A hora de agora, como no relógio da barra de tarefas.
pub fn clock() -> String {
    let mut now = unsafe { mem::zeroed() };
    unsafe { GetLocalTime(&mut now) };
    format!("{:02}:{:02}", now.wHour, now.wMinute)
}
