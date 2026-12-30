//! A notificação do Windows de versão nova, com os botões Instalar agora e Depois.
//!
//! Um programa fora da Loja só notifica com um nome registrado, que dá o título e o ícone do cabeçalho. Os botões abrem um
//! endereço `kage-rgb:...`, e o Windows chama a janela com ele, mesmo dias depois. Os dois registros são só deste usuário, e só
//! são gravados quando há versão nova para avisar.

use std::path::Path;
use std::ptr;

use rgb_core::Config;
use rgb_core::release::Ask;
use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{NotificationSetting, ToastNotification, ToastNotificationManager};
use windows_core::HSTRING;
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};

use crate::single::{LATER, SCHEME};
use crate::system::wide;

const APP: &str = "LucasDias777.KageRGB";
const LOGO: &[u8] = include_bytes!("../../../assets/brand/aviso.png");
/// A imagem larga do alto da notificação.
const BANNER: &[u8] = include_bytes!("../../../assets/brand/aviso-faixa.jpg");

pub fn show(version: &str, current: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let logo = Config::folder().join("aviso.png");
    let banner = logo.with_file_name("aviso-faixa.jpg");
    register(APP, SCHEME, &exe, &logo)?;
    place(&banner, BANNER)?;
    send(APP, &text(version, current, &logo, &banner), true).map_err(|e| e.message())
}

/// Tira da central de notificações o aviso de uma versão que já foi instalada.
pub fn clear() {
    if Config::folder().join("aviso.png").exists() {
        let _ = ToastNotificationManager::History().and_then(|h| h.ClearWithId(&HSTRING::from(APP)));
    }
}

/// O Windows lê as imagens do disco. Só grava quando muda.
fn place(path: &Path, image: &[u8]) -> Result<(), String> {
    if std::fs::metadata(path).map(|m| m.len()).ok() == Some(image.len() as u64) {
        return Ok(());
    }
    std::fs::write(path, image).map_err(|e| format!("não gravou a imagem da notificação ({e})"))
}

fn register(app: &str, scheme: &str, exe: &Path, logo: &Path) -> Result<(), String> {
    place(logo, LOGO)?;
    let (app, url) = (format!(r"Software\Classes\AppUserModelId\{app}"), format!(r"Software\Classes\{scheme}"));
    set(&app, "DisplayName", "Kage RGB")?;
    set(&app, "IconUri", &logo.display().to_string())?;
    set(&url, "", "URL:Kage RGB")?;
    set(&url, "URL Protocol", "")?;
    set(&format!(r"{url}\shell\open\command"), "", &format!("\"{}\" \"%1\"", exe.display()))
}

fn set(key: &str, name: &str, value: &str) -> Result<(), String> {
    let value = wide(value);
    let done = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), if name.is_empty() { ptr::null() } else { wide(name).as_ptr() }, REG_SZ, value.as_ptr().cast(), (value.len() * 2) as u32) };
    if done == 0 { Ok(()) } else { Err(format!("o Windows não registrou a notificação (erro {done})")) }
}

fn text(version: &str, current: &str, logo: &Path, banner: &Path) -> String {
    let [logo, banner] = [logo, banner].map(|p| format!("file:///{}", p.display().to_string().replace('\\', "/")));
    let [open, install] = [Ask::Updates, Ask::Install].map(|a| format!("{SCHEME}:{}", a.arg()));
    let [open, install, later, logo, banner, title, body] = [
        open,
        install,
        format!("{SCHEME}:{LATER}/{version}"),
        logo,
        banner,
        format!("Kage RGB {version} disponível"),
        format!("Você está na {current}. Instalar leva alguns segundos e mantém luzes, presets e ajustes."),
    ]
    .map(|t| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;"));
    format!(
        "<toast launch=\"{open}\" activationType=\"protocol\"><visual><binding template=\"ToastGeneric\">\
         <text>{title}</text><text>{body}</text><image placement=\"appLogoOverride\" src=\"{logo}\"/>\
         <image placement=\"hero\" src=\"{banner}\"/></binding></visual>\
         <actions><action content=\"Instalar agora\" activationType=\"protocol\" arguments=\"{install}\"/>\
         <action content=\"Depois\" activationType=\"protocol\" arguments=\"{later}\"/></actions></toast>"
    )
}

/// `popup` falso manda direto para a central de notificações, sem aparecer na tela.
fn send(app: &str, xml: &str, popup: bool) -> windows_core::Result<()> {
    let document = XmlDocument::new()?;
    document.LoadXml(&HSTRING::from(xml))?;
    let toast = ToastNotification::CreateToastNotification(&document)?;
    toast.SetTag(&HSTRING::from("atualizacao"))?;
    toast.SetSuppressPopup(!popup)?;
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(app))?;
    // Para um programa registrado só pelo nome, o Windows pode não saber responder: mostra assim mesmo.
    if notifier.Setting().is_ok_and(|s| s != NotificationSetting::Enabled) {
        return Err(windows_core::Error::new(windows_core::HRESULT(0x8007_0005_u32 as i32), "as notificações do Kage RGB estão desligadas"));
    }
    notifier.Show(&toast)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Registry::RegDeleteTreeW;

    #[test]
    fn o_aviso_e_um_xml_valido_ate_com_versao_estranha() {
        let xml = text("0.9.1<&\">", "0.9.0", Path::new(r"C:\Users\João & Cia\aviso.png"), Path::new(r"C:\Users\João & Cia\faixa.jpg"));
        XmlDocument::new().unwrap().LoadXml(&HSTRING::from(xml.as_str())).unwrap();
        for piece in ["kage-rgb:atualizacoes", "kage-rgb:atualizar", "kage-rgb:depois/0.9.1", "file:///C:/Users/"] {
            assert!(xml.contains(piece), "{piece}");
        }
    }

    /// Com um nome de teste, e sem aparecer na tela: vai para a central de notificações e sai de lá.
    #[test]
    #[ignore = "mexe no registro e na central de notificações do usuário"]
    fn o_windows_aceita_o_aviso() {
        let (app, scheme) = ("LucasDias777.KageRGB.Teste", "kage-rgb-teste");
        let logo = std::env::temp_dir().join("kage-rgb-aviso-teste.png");
        register(app, scheme, Path::new(r"C:\Kage\kage-rgb.exe"), &logo).unwrap();
        let sent = send(app, &text("9.9.9", "0.9.0", &logo, &logo), false);
        std::thread::sleep(std::time::Duration::from_millis(500));
        let history = ToastNotificationManager::History().unwrap();
        let id = HSTRING::from(app);
        let kept = history.GetHistoryWithId(&id).and_then(|list| list.Size());
        let _ = history.ClearWithId(&id);
        for key in [format!(r"Software\Classes\AppUserModelId\{app}"), format!(r"Software\Classes\{scheme}")] {
            assert_eq!(unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(&key).as_ptr()) }, 0);
        }
        let _ = std::fs::remove_file(&logo);
        sent.unwrap();
        assert_eq!(kept.unwrap(), 1);
    }
}
