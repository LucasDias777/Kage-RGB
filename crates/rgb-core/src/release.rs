//! As versões do Kage RGB: qual é mais nova, o que já se sabe da última publicada, e os pedidos que o motor, a notificação do
//! Windows e uma segunda abertura fazem à janela.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Config;

/// `kage-rgb.exe --procurar`: vê se saiu versão nova, avisa se precisar e sai, sem abrir janela.
pub const LOOK_ARG: &str = "--procurar";
/// `kage-rgb.exe --abrir atualizacoes`: abre já nesta tela.
pub const OPEN_ARG: &str = "--abrir";
/// Quem escolheu "Depois" só ouve falar da mesma versão três dias mais tarde.
pub const LATER: u64 = 3 * 24 * 60 * 60;

/// "v1.10.2-beta" vira [1, 10, 2]; o que vem depois do "-" não conta.
fn numbers(version: &str) -> Vec<u64> {
    let core = version.trim().trim_start_matches(['v', 'V']).split(['-', '+']).next().unwrap_or("");
    core.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

pub fn is_newer(candidate: &str, current: &str) -> bool {
    let (mut a, mut b) = (numbers(candidate), numbers(current));
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    a > b
}

/// O que a janela pode ser chamada a mostrar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    Show,
    Updates,
    News,
    /// Saiu versão nova com a janela aberta: ela avisa num cartão.
    NewVersion,
    /// "Instalar agora" na notificação do Windows.
    Install,
}

impl Ask {
    pub const ALL: [(Ask, &str); 5] =
        [(Ask::Show, "inicio"), (Ask::Updates, "atualizacoes"), (Ask::News, "novidades"), (Ask::NewVersion, "versao-nova"), (Ask::Install, "atualizar")];

    pub fn arg(self) -> &'static str {
        Ask::ALL.iter().find(|(a, _)| *a == self).map_or("", |(_, name)| name)
    }

    pub fn from_arg(arg: &str) -> Option<Ask> {
        Ask::ALL.iter().find(|(_, name)| *name == arg).map(|(a, _)| *a)
    }

    /// O número que vai na mensagem para a janela aberta.
    pub fn code(self) -> usize {
        self as usize
    }

    pub fn from_code(code: usize) -> Option<Ask> {
        Ask::ALL.iter().map(|(a, _)| *a).find(|a| a.code() == code)
    }
}

/// O que se sabe da última versão publicada, para o menu da bandeja e para não repetir a notificação.
#[derive(Clone, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Known {
    pub latest: String,
    /// A versão de que o Windows já avisou, e quando.
    pub told: String,
    pub told_at: u64,
}

impl Known {
    fn path() -> PathBuf {
        Config::folder().join("versao.json")
    }

    pub fn load() -> Known {
        std::fs::read_to_string(Known::path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(Config::folder());
        let _ = std::fs::write(Known::path(), serde_json::to_vec(self).unwrap_or_default());
    }

    /// Já é hora de avisar desta versão pelo Windows?
    pub fn may_tell(&self, version: &str, now: u64) -> bool {
        self.told != version || now >= self.told_at.saturating_add(LATER)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_versao_se_compara_por_numero_e_nao_por_texto() {
        assert!(is_newer("v0.10.0", "0.9.9") && is_newer("1.0", "0.9.9") && is_newer("0.9.1", "0.9.0"));
        assert!(!is_newer("v0.9.0", "0.9.0") && !is_newer("0.9.0-beta", "0.9.0") && !is_newer("0.8.9", "0.9.0") && !is_newer("", "0.9.0"));
    }

    #[test]
    fn todo_pedido_passa_pela_mensagem_e_pela_linha_de_comando() {
        for (ask, _) in Ask::ALL {
            assert_eq!((Ask::from_arg(ask.arg()), Ask::from_code(ask.code())), (Some(ask), Some(ask)));
        }
        assert_eq!((Ask::from_arg("formatar"), Ask::from_code(99)), (None, None));
    }

    #[test]
    fn a_mesma_versao_so_volta_a_ser_avisada_depois_do_prazo() {
        let known = Known { told: "0.9.1".into(), told_at: 1_000, ..Known::default() };
        assert!(!known.may_tell("0.9.1", 1_000 + LATER - 1));
        assert!(known.may_tell("0.9.1", 1_000 + LATER) && known.may_tell("0.9.2", 1_001));
    }
}
