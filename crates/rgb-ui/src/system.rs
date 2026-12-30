//! O que a janela pede ao Windows: achar o motor, abrir com o PC, saber de outro programa de luz.

use std::{mem, ptr};

use rgb_core::state::ENGINE_CLASS;
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
use windows_sys::Win32::System::Threading::{CreateMutexW, INFINITE, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHDefExtractIconW, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, ICON_BIG, ICON_SMALL, IsIconic, PostMessageW, SW_HIDE, SW_RESTORE, SendMessageW, SetForegroundWindow, ShowWindow, WM_CLOSE, WM_SETICON,
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "Kage RGB";
/// Programas que mandam no mesmo controlador: com dois ao mesmo tempo, a luz pisca entre um e outro.
const RIVALS: [(&str, &str); 4] = [("rgbfusion.exe", "RGB Fusion"), ("selledv2.exe", "RGB Fusion"), ("openrgb.exe", "OpenRGB"), ("signalrgb.exe", "SignalRGB")];

fn wide(text: &str) -> Vec<u16> {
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

/// `false`: já há uma janela do Kage RGB, e ela veio para a frente.
pub fn only_one() -> bool {
    if rehearsal() {
        return true;
    }
    unsafe {
        CreateMutexW(ptr::null(), 0, wide("KageRgbJanela").as_ptr());
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        let window = window();
        if !window.is_null() {
            ShowWindow(window, SW_RESTORE);
            SetForegroundWindow(window);
        }
        false
    }
}

fn window() -> HWND {
    unsafe { FindWindowW(wide("Window Class").as_ptr(), wide(title()).as_ptr()) }
}

pub fn minimized() -> bool {
    let window = window();
    !window.is_null() && unsafe { IsIconic(window) } != 0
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
    let engine = engine();
    if !engine.is_null() && !rehearsal() {
        unsafe { PostMessageW(engine, message, value, 0) };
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
