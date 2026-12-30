//! Motor do Kage RGB: um ícone na bandeja e a thread que pinta as luzes. A janela só grava o `config.json` e avisa.

#![windows_subsystem = "windows"]

mod graphics;
mod lights;
mod memory;

use std::cell::RefCell;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;
use std::{mem, ptr};

use lights::Order;
use rgb_core::release::{Ask, Known, LOOK_ARG, OPEN_ARG, is_newer};
use rgb_core::state::{ENGINE_CLASS, MSG_FANS, MSG_FIND, MSG_MEMORY, MSG_ORDER, MSG_RELOAD};
use rgb_core::{Config, Effect, Family, now};
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::{POWERBROADCAST_SETTING, RegisterPowerSettingNotification};
use windows_sys::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics,
    DEVICE_NOTIFY_WINDOW_HANDLE, HMENU, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, MSG, PBT_APMRESUMEAUTOMATIC, PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE, PostMessageW, PostQuitMessage,
    RegisterClassW, RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON, SetForegroundWindow, SetMenuDefaultItem, SetTimer, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu,
    WM_CLOSE, WM_DESTROY, WM_ENDSESSION, WM_LBUTTONDBLCLK, WM_NULL, WM_POWERBROADCAST, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_OVERLAPPED,
};

/// WM_APP + 48: o ícone da bandeja.
const MSG_TRAY: u32 = 0x8030;
const ID_OPEN: usize = 1;
const ID_ON: usize = 2;
const ID_EXIT: usize = 3;
const ID_CAROUSEL: usize = 4;
const ID_UPDATE: usize = 5;
const ID_EFFECT: usize = 100;
const ID_OWN: usize = 500;
const ID_PRESET: usize = 1000;
/// Procurar versão nova: um pouco depois de o PC ligar e, daí em diante, a cada 12 horas.
const LOOK: usize = 1;
const FIRST_LOOK: u32 = 30_000;
const NEXT_LOOK: u32 = 12 * 60 * 60 * 1000;
/// Quanto segurar a suspensão até as luzes se apagarem. O Windows dá 2 segundos a cada programa.
const LIGHTS_OUT: Duration = Duration::from_millis(1_500);

struct App {
    orders: Sender<Order>,
    lights: Option<std::thread::JoinHandle<()>>,
    /// O Explorer reiniciou: o ícone precisa voltar.
    taskbar: u32,
    /// O ícone da bandeja está à mostra.
    tray: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn main() {
    unsafe {
        CreateMutexW(ptr::null(), 0, wide("KageRgbMotor").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        let config = Config::load(&Config::path());
        let shown = config.tray;
        let (orders, lights) = lights::start(config);
        let taskbar = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
        APP.set(Some(App { orders, lights: Some(lights), taskbar, tray: false }));

        let class = wide(ENGINE_CLASS);
        let instance = GetModuleHandleW(ptr::null());
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(events), hInstance: instance, lpszClassName: class.as_ptr(), ..mem::zeroed() });
        // Janela de verdade, só que nunca mostrada: a que é só de mensagens não fica sabendo da suspensão do PC.
        let window = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), WS_OVERLAPPED, 0, 0, 0, 0, ptr::null_mut(), ptr::null_mut(), instance, ptr::null());
        show_tray(window, shown);
        RegisterPowerSettingNotification(window, &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
        SetTimer(window, LOOK, FIRST_LOOK, None);
        let mut msg: MSG = mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
    }
}

fn order(order: Order) {
    APP.with_borrow(|app| {
        if let Some(app) = app {
            let _ = app.orders.send(order);
        }
    });
}

/// Deixa as luzes numa cor parada e espera o chip receber.
fn finish(shutdown: bool) {
    order(Order::Quit { shutdown });
    let thread = APP.with_borrow_mut(|app| app.as_mut().and_then(|a| a.lights.take()));
    if let Some(thread) = thread {
        let _ = thread.join();
    }
}

/// Apaga tudo e espera: dormindo, a placa-mãe continua alimentando os LEDs, e o último quadro ficaria aceso a noite inteira.
fn sleep() {
    let (done, wait) = channel();
    order(Order::Sleep(done));
    let _ = wait.recv_timeout(LIGHTS_OUT);
}

unsafe extern "system" fn events(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        MSG_RELOAD => {
            let config = Config::load(&Config::path());
            show_tray(window, config.tray);
            order(Order::Play(config));
        }
        MSG_FIND => order(Order::Find(wparam)),
        MSG_ORDER => order(Order::Raw(wparam as u32, lparam as usize)),
        MSG_MEMORY => order(Order::Memory),
        MSG_FANS => order(Order::Look),
        WM_TIMER if wparam == LOOK => {
            unsafe { SetTimer(window, LOOK, NEXT_LOOK, None) };
            // Quem vai à internet é a janela, sem aparecer: o motor não precisa carregar isso para sempre.
            if Config::load(&Config::path()).check_updates {
                open_window(&[LOOK_ARG]);
            }
        }
        MSG_TRAY if lparam as u32 == WM_LBUTTONDBLCLK => open_window(&[]),
        MSG_TRAY if lparam as u32 == WM_RBUTTONUP => menu(window),
        WM_POWERBROADCAST if wparam as u32 == PBT_APMSUSPEND => sleep(),
        WM_POWERBROADCAST if wparam as u32 == PBT_APMRESUMEAUTOMATIC => order(Order::Reopen),
        WM_POWERBROADCAST if wparam as u32 == PBT_POWERSETTINGCHANGE => {
            // O Windows só manda aqui o estado do monitor, que foi o único pedido: 0 é desligado.
            let on = unsafe { (*(lparam as *const POWERBROADCAST_SETTING)).Data[0] } != 0;
            order(Order::Screen(on));
        }
        WM_ENDSESSION if wparam != 0 => finish(true),
        WM_CLOSE => unsafe {
            DestroyWindow(window);
        },
        WM_DESTROY => {
            show_tray(window, false);
            finish(false);
            unsafe { PostQuitMessage(0) };
        }
        _ if APP.with_borrow(|a| a.as_ref().is_some_and(|a| a.taskbar == msg && a.tray)) => tray(window, NIM_ADD),
        _ => return unsafe { DefWindowProcW(window, msg, wparam, lparam) },
    }
    // Quem trata WM_POWERBROADCAST responde "sim".
    LRESULT::from(msg == WM_POWERBROADCAST)
}

fn show_tray(window: HWND, on: bool) {
    let before = APP.with_borrow_mut(|a| a.as_mut().map(|a| std::mem::replace(&mut a.tray, on)));
    if before.is_some_and(|before| before != on) {
        tray(window, if on { NIM_ADD } else { NIM_DELETE });
    }
}

fn tray(window: HWND, what: u32) {
    unsafe {
        let icon = LoadImageW(GetModuleHandleW(ptr::null()), 1 as _, IMAGE_ICON, GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_DEFAULTCOLOR);
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: MSG_TRAY,
            hIcon: icon,
            ..mem::zeroed()
        };
        for (to, from) in data.szTip.iter_mut().zip(wide("Kage RGB")) {
            *to = from;
        }
        Shell_NotifyIconW(what, &data);
    }
}

fn open_window(args: &[&str]) {
    if let Ok(me) = std::env::current_exe() {
        let _ = std::process::Command::new(me.with_file_name("kage-rgb.exe")).args(args).spawn();
    }
}

fn menu(window: HWND) {
    let mut config = Config::load(&Config::path());
    if let Some((at, _)) = config.riding(now()) {
        config.wear(at);
    }
    // Com tudo sincronizado, o menu mostra o efeito em uso.
    let scene = (config.groups.len() == 1).then(|| (config.groups[0].scene.effect, config.groups[0].scene.own));
    let picked = unsafe {
        let add = |menu: HMENU, id: usize, text: &str, checked: bool| {
            AppendMenuW(menu, MF_STRING | if checked { MF_CHECKED } else { 0 }, id, wide(text).as_ptr());
        };
        let (root, effects, presets) = (CreatePopupMenu(), CreatePopupMenu(), CreatePopupMenu());
        for (i, preset) in config.presets.iter().enumerate() {
            // No menu, o "&" sublinha a letra seguinte: dobrado, aparece como ele mesmo.
            add(presets, ID_PRESET + i, &preset.name.replace('&', "&&"), preset.groups == config.groups);
        }
        for (family, name) in Family::ALL {
            let list = CreatePopupMenu();
            for (i, effect) in Effect::ALL.into_iter().enumerate().filter(|(_, e)| e.family() == family) {
                add(list, ID_EFFECT + i, effect.traits().name, scene == Some((effect, None)));
            }
            AppendMenuW(effects, MF_POPUP, list as usize, wide(name).as_ptr());
        }
        if !config.own.is_empty() {
            let list = CreatePopupMenu();
            for (i, own) in config.own.iter().enumerate() {
                add(list, ID_OWN + i, &own.name.replace('&', "&&"), scene.is_some_and(|(_, id)| id == Some(own.id)));
            }
            AppendMenuW(effects, MF_POPUP, list as usize, wide("Meus efeitos").as_ptr());
        }
        add(root, ID_OPEN, "Abrir o Kage RGB", false);
        SetMenuDefaultItem(root, ID_OPEN as u32, 0);
        AppendMenuW(root, MF_SEPARATOR, 0, ptr::null());
        add(root, ID_ON, "Luzes ligadas", config.on);
        if !config.presets.is_empty() {
            AppendMenuW(root, MF_POPUP, presets as usize, wide("Presets").as_ptr());
            add(root, ID_CAROUSEL, "Carrossel", config.carousel.on);
        }
        AppendMenuW(root, MF_POPUP, effects as usize, wide("Efeito em tudo").as_ptr());
        AppendMenuW(root, MF_SEPARATOR, 0, ptr::null());
        let latest = Known::load().latest;
        let found = is_newer(&latest, env!("CARGO_PKG_VERSION"));
        add(root, ID_UPDATE, &if found { format!("Instalar a versão {latest}") } else { "Atualizações".into() }, false);
        add(root, ID_EXIT, "Sair", false);
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        // Sem isto, o menu não fecha ao clicar fora.
        SetForegroundWindow(window);
        let picked = TrackPopupMenu(root, TPM_RETURNCMD | TPM_RIGHTBUTTON, at.x, at.y, 0, window, ptr::null());
        PostMessageW(window, WM_NULL, 0, 0);
        DestroyMenu(root);
        picked as usize
    };
    match picked {
        ID_OPEN => open_window(&[]),
        ID_UPDATE => open_window(&[OPEN_ARG, Ask::Updates.arg()]),
        ID_EXIT => unsafe {
            DestroyWindow(window);
        },
        ID_ON => config.on = !config.on,
        ID_CAROUSEL => config.ride(!config.carousel.on, now()),
        at if at >= ID_PRESET => {
            config.on = true;
            config.carousel.on = false;
            config.wear(at - ID_PRESET);
        }
        at if at >= ID_EFFECT => {
            config.on = true;
            config.carousel.on = false;
            let all: Vec<u32> = config.parts.iter().map(|p| p.id).collect();
            let own = at.checked_sub(ID_OWN).and_then(|i| config.own.get(i)).map(|o| o.id);
            if let Some(group) = config.join(&all) {
                group.off = false;
                group.scene.own = own;
                if own.is_none() {
                    group.scene.effect = Effect::ALL[(at - ID_EFFECT).min(Effect::ALL.len() - 1)];
                }
            }
        }
        _ => {}
    }
    if picked == ID_ON || picked == ID_CAROUSEL || picked >= ID_EFFECT {
        let _ = config.save(&Config::path());
        order(Order::Play(config));
    }
}
