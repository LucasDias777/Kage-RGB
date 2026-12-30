//! Os presets em arquivo: a janela do Windows que escolhe onde salvar ou o que abrir. Ela roda numa thread própria, para as luzes
//! da tela não congelarem atrás dela.

use std::path::PathBuf;
use std::ptr;
use std::sync::Mutex;

use rgb_core::Album;
use rgb_core::album::{EXTENSION, Fault};
use slint::ComponentHandle;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};

use crate::{AppWindow, frame, system::wide};

/// O arquivo lido, à espera da janela.
static ARRIVED: Mutex<Option<Album>> = Mutex::new(None);

fn explain(fault: Fault, saving: bool) -> &'static str {
    match fault {
        Fault::Disk if saving => "O Windows não deixou salvar o arquivo.",
        Fault::Disk => "O Windows não deixou abrir o arquivo.",
        Fault::Strange => "Este arquivo não tem presets do Kage RGB.",
        Fault::Newer => "Este arquivo é de uma versão mais nova do Kage RGB.",
    }
}

/// Um nome que o Windows aceita para um arquivo.
fn file_name(name: &str) -> String {
    let clean: String = name.chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { '-' } else { c }).collect();
    let clean = clean.trim().trim_end_matches('.');
    if clean.is_empty() { "Presets".into() } else { clean.into() }
}

/// O caminho escolhido, ou nada se a pessoa desistiu. `suggestion` é para salvar; sem ela, é para abrir.
fn choose(owner: HWND, suggestion: Option<&str>) -> Option<PathBuf> {
    let mut path = [0u16; 2048];
    if let Some(name) = suggestion {
        path.iter_mut().zip(file_name(name).encode_utf16().take(120)).for_each(|(to, from)| *to = from);
    }
    let filter = wide(&format!("Presets do Kage RGB\0*.{EXTENSION}\0"));
    let (extension, title) = (wide(EXTENSION), wide(if suggestion.is_some() { "Salvar presets" } else { "Importar presets" }));
    let common = OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_HIDEREADONLY | OFN_PATHMUSTEXIST;
    unsafe {
        let mut ask = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: owner,
            lpstrFilter: filter.as_ptr(),
            lpstrFile: path.as_mut_ptr(),
            nMaxFile: path.len() as u32,
            lpstrTitle: title.as_ptr(),
            lpstrDefExt: extension.as_ptr(),
            Flags: common | if suggestion.is_some() { OFN_OVERWRITEPROMPT } else { OFN_FILEMUSTEXIST },
            ..std::mem::zeroed()
        };
        CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let chosen = if suggestion.is_some() { GetSaveFileNameW(&mut ask) } else { GetOpenFileNameW(&mut ask) } != 0;
        CoUninitialize();
        let len = path.iter().position(|c| *c == 0).unwrap_or(0);
        (chosen && len > 0).then(|| PathBuf::from(String::from_utf16_lossy(&path[..len])))
    }
}

/// Pergunta onde salvar e salva. `done` é o que dizer quando der certo.
pub fn send(ui: &AppWindow, album: Album, name: String, done: String) {
    let (weak, owner) = (ui.as_weak(), frame::hwnd(ui.window()).unwrap_or(ptr::null_mut()) as isize);
    std::thread::spawn(move || {
        let Some(path) = choose(owner as HWND, Some(&name)) else { return };
        let saved = album.save(&path);
        let _ = weak.upgrade_in_event_loop(move |ui| match saved {
            Ok(()) => ui.invoke_noticed(done.into(), false),
            Err(fault) => ui.invoke_noticed(explain(fault, true).into(), true),
        });
    });
}

/// Pergunta que arquivo abrir e o lê. A janela o pega com `arrived`.
pub fn bring(ui: &AppWindow) {
    let (weak, owner) = (ui.as_weak(), frame::hwnd(ui.window()).unwrap_or(ptr::null_mut()) as isize);
    std::thread::spawn(move || {
        let Some(path) = choose(owner as HWND, None) else { return };
        let read = Album::load(&path);
        let _ = weak.upgrade_in_event_loop(move |ui| match read {
            Ok(album) => {
                *ARRIVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(album);
                ui.invoke_presets_arrived();
            }
            Err(fault) => ui.invoke_noticed(explain(fault, false).into(), true),
        });
    });
}

pub fn arrived() -> Option<Album> {
    ARRIVED.lock().unwrap_or_else(|e| e.into_inner()).take()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_nome_do_preset_vira_nome_de_arquivo() {
        assert_eq!(file_name("Pôr do sol"), "Pôr do sol");
        assert_eq!(file_name("Sala: 1/2?"), "Sala- 1-2-");
        assert_eq!((file_name("  "), file_name("...")), ("Presets".into(), "Presets".into()));
    }
}
