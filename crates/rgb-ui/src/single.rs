//! Uma janela por vez, e os pedidos que chegam a ela: da bandeja, da notificação do Windows ou de uma segunda abertura. Quem vem
//! depois entrega o pedido à janela que já existe e sai.
//!
//! Na atualização é a versão antiga que abre a nova. A nova espera a antiga fechar, em vez de se entregar a ela: senão as duas
//! sairiam e o Kage RGB não voltaria para a tela.

use std::cell::{Cell, RefCell};
use std::ptr;
use std::time::Duration;

use rgb_core::Config;
use rgb_core::release::{Ask, OPEN_ARG};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM};
use windows_sys::Win32::System::Threading::{CreateMutexW, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, GetWindowThreadProcessId, IsIconic, PostMessageW, RegisterWindowMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow, WM_CLOSE,
};

use crate::system::{rehearsal, wide, window};

/// `kage-rgb.exe --apos-atualizar <processo>`: aberto pela versão anterior, que está fechando.
pub const AFTER_ARG: &str = "--apos-atualizar";
/// Quanto esperar a versão anterior fechar sozinha e, depois, pedindo.
const ALONE: u32 = 5_000;
const ASKED: u32 = 10_000;
/// O endereço dos botões da notificação: `kage-rgb:atualizar`.
pub const SCHEME: &str = "kage-rgb";
/// `kage-rgb:depois/0.9.1`, que não abre a janela.
pub const LATER: &str = "depois";

type OnAsk = Box<dyn Fn(Ask)>;

thread_local! {
    static MESSAGE: Cell<u32> = const { Cell::new(0) };
    static ON_ASK: RefCell<Option<OnAsk>> = const { RefCell::new(None) };
}

fn message() -> u32 {
    unsafe { RegisterWindowMessageW(wide("KageRgbJanelaPedido").as_ptr()) }
}

/// O que veio depois de `flag` na linha de comando.
fn after(flag: &str) -> Option<String> {
    std::env::args().skip_while(|a| a != flag).nth(1)
}

/// O pedido dentro de um endereço `kage-rgb:atualizar`. O Windows pode pôr uma barra no fim.
fn request(arg: &str) -> Option<&str> {
    let (scheme, request) = arg.split_once(':')?;
    scheme.eq_ignore_ascii_case(SCHEME).then(|| request.trim_matches('/'))
}

/// A tela pedida na linha de comando ou pela notificação; sem pedido, só abrir.
pub fn asked() -> Ask {
    let notice = std::env::args().skip(1).find_map(|a| request(&a).and_then(Ask::from_arg));
    notice.or_else(|| after(OPEN_ARG).and_then(|name| Ask::from_arg(&name))).unwrap_or(Ask::Show)
}

/// "Depois" na notificação: guarda o prazo e não há mais nada a fazer.
pub fn later() -> bool {
    let version = std::env::args().skip(1).find_map(|a| {
        let (what, version) = request(&a)?.split_once('/')?;
        (what == LATER).then(|| version.to_string())
    });
    let Some(version) = version else { return false };
    let mut config = Config::load(&Config::path());
    config.announce_later(&version, seconds());
    let _ = config.save(&Config::path());
    true
}

pub fn seconds() -> u64 {
    rgb_core::now() as u64
}

fn ended(process: u32, limit: u32) -> bool {
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, process);
        if handle.is_null() {
            return true;
        }
        let ended = WaitForSingleObject(handle, limit) == WAIT_OBJECT_0;
        CloseHandle(handle);
        ended
    }
}

/// Depois de uma atualização, espera a versão anterior sair.
pub fn wait_for_previous() {
    let Some(process) = after(AFTER_ARG).and_then(|p| p.parse().ok()) else { return };
    if ended(process, ALONE) {
        return;
    }
    let window = window();
    let mut owner = 0;
    unsafe {
        if !window.is_null() && GetWindowThreadProcessId(window, &mut owner) != 0 && owner == process {
            PostMessageW(window, WM_CLOSE, 0, 0);
        }
    }
    ended(process, ASKED);
}

/// `false`: já há uma janela do Kage RGB. Ela veio para a frente e recebeu o pedido.
pub fn only_one(ask: Ask) -> bool {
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
            if IsIconic(window) != 0 {
                ShowWindow(window, SW_RESTORE);
            }
            SetForegroundWindow(window);
            if ask != Ask::Show {
                PostMessageW(window, message(), ask.code(), 0);
            }
        }
        false
    }
}

/// Entrega o pedido à janela, se houver uma à vista.
pub fn tell_window(ask: Ask) -> bool {
    let window = window();
    unsafe { !window.is_null() && IsIconic(window) == 0 && PostMessageW(window, message(), ask.code(), 0) != 0 }
}

/// Deixa o processo recém-aberto tomar a frente da tela.
pub fn allow_front(process: u32) {
    unsafe { AllowSetForegroundWindow(process) };
}

/// Passa a atender os pedidos. Chamar com a janela já na tela.
pub fn listen(window: HWND, on_ask: impl Fn(Ask) + 'static) {
    MESSAGE.set(message());
    ON_ASK.set(Some(Box::new(on_ask)));
    unsafe { SetWindowSubclass(window, Some(hear), 1, 0) };
}

/// Para de atender. Quem atende segura o programa inteiro: solto só no fim do processo, a placa de vídeo seria devolvida com o
/// Windows já desmontando tudo, e ele registra uma queda.
pub fn hush() {
    MESSAGE.set(0);
    drop(ON_ASK.take());
}

unsafe extern "system" fn hear(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, _: usize, _: usize) -> LRESULT {
    if msg != MESSAGE.get() || msg == 0 {
        return unsafe { DefSubclassProc(window, msg, wparam, lparam) };
    }
    if let Some(ask) = Ask::from_code(wparam) {
        // Fora do tratamento da mensagem, para a tela não ser mexida no meio de um evento.
        slint::Timer::single_shot(Duration::ZERO, move || {
            ON_ASK.with_borrow(|on_ask| {
                if let Some(run) = on_ask {
                    run(ask);
                }
            });
        });
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_o_endereco_do_kage_rgb_vira_pedido() {
        assert_eq!(request("kage-rgb:atualizar").and_then(Ask::from_arg), Some(Ask::Install));
        assert_eq!(request("KAGE-RGB:atualizacoes/").and_then(Ask::from_arg), Some(Ask::Updates));
        assert_eq!(request("kage-rgb:depois/0.9.1").and_then(|r| r.split_once('/')), Some((LATER, "0.9.1")));
        assert_eq!((request("kage:atualizar"), request("http://exemplo"), request("--abrir")), (None, None, None));
        assert_eq!(request("kage-rgb:formatar").and_then(Ask::from_arg), None);
    }
}
