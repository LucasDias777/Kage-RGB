//! Mandar no Kage RGB de fora, sem abrir a janela: um atalho do Windows, uma tecla do G HUB ou do Stream Deck.
//!
//! `kage-rgb.exe --preset "Pôr do sol"` põe um preset, e `kage-rgb.exe --luzes trocar` acende ou apaga tudo.

use rgb_core::Config;
use rgb_core::state::MSG_RELOAD;

use crate::search::plain;
use crate::system;

const PRESET: &str = "--preset";
const LIGHTS: &str = "--luzes";

/// Faz o pedido nesta configuração; `false`, se ele não existe.
fn apply(config: &mut Config, flag: &str, what: &str) -> bool {
    let what = plain(what.trim());
    if flag == PRESET {
        let Some(at) = config.presets.iter().position(|p| plain(p.name.trim()) == what) else { return false };
        (config.on, config.carousel.on) = (true, false);
        config.wear(at);
        return true;
    }
    config.on = match what.as_str() {
        "ligar" => true,
        "desligar" => false,
        "trocar" => !config.on,
        _ => return false,
    };
    true
}

/// O código de saída, se o programa foi chamado para isto: 0 deu certo, 1 o pedido não existe.
pub fn run() -> Option<i32> {
    let mut args = std::env::args().skip(1).skip_while(|a| a != PRESET && a != LIGHTS);
    let (flag, what) = (args.next()?, args.next().unwrap_or_default());
    let mut config = Config::load(&Config::path());
    if !apply(&mut config, &flag, &what) {
        return Some(1);
    }
    let saved = config.save(&Config::path()).is_ok();
    system::tell(MSG_RELOAD, 0);
    system::start_engine();
    Some(i32::from(!saved))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_preset_vem_pelo_nome_sem_ligar_para_acento() {
        let mut c = Config::default();
        c.on = false;
        c.carousel.on = true;
        let wanted = c.presets.iter().position(|p| p.name == "Pôr do sol").unwrap();
        assert!(apply(&mut c, PRESET, " por do SOL "));
        assert_eq!((c.on, c.carousel.on, c.groups == c.presets[wanted].groups), (true, false, true));
        let before = c.clone();
        assert!(!apply(&mut c, PRESET, "Não existe") && !apply(&mut c, PRESET, ""));
        assert_eq!(c, before);
    }

    #[test]
    fn as_luzes_ligam_desligam_e_trocam() {
        let mut c = Config::default();
        for (what, on) in [("desligar", false), ("trocar", true), ("trocar", false), ("LIGAR", true)] {
            assert!(apply(&mut c, LIGHTS, what));
            assert_eq!(c.on, on, "{what}");
        }
        assert!(!apply(&mut c, LIGHTS, "explodir"));
    }
}
