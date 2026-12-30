//! O recado do motor para a janela: se achou o controlador e qual é. A janela só lê.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Config;
use crate::memory::Trouble;

/// A janela invisível do motor, e as mensagens que ele entende.
pub const ENGINE_CLASS: &str = "KageRgbEvents";
/// WM_APP + 1: o `config.json` mudou.
pub const MSG_RELOAD: u32 = 0x8001;
/// WM_APP + 2: mostra onde está cada peça. O número da peça vai em wparam; 0 volta ao normal, e `FIND_ALL` pinta cada uma com
/// a sua cor, a mesma da tela.
pub const MSG_FIND: u32 = 0x8002;
pub const FIND_ALL: usize = 0xFFFF;
/// WM_APP + 3: o ajudante da memória foi instalado ou tirado.
pub const MSG_MEMORY: u32 = 0x8003;
/// WM_APP + 4: a janela está mostrando a velocidade das ventoinhas e quer uma medida nova.
pub const MSG_FANS: u32 = 0x8004;
/// WM_APP + 5: acende só um dos três bytes de cor nas saídas de uma peça, para a pessoa dizer que cor viu. O número da peça vai em
/// wparam (0 termina) e o byte, de 0 a 2, em lparam.
pub const MSG_ORDER: u32 = 0x8005;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Fan {
    pub rpm: u16,
    /// A temperatura do processador, em graus.
    pub heat: u8,
}

#[derive(Clone, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub connected: bool,
    /// O nome que o chip dá: "IT5702-GIGABYTE V2.0.10.0".
    pub chip: String,
    /// O ajudante da memória está instalado e respondeu.
    pub memory: bool,
    /// A versão do combinado que ele fala; 0, sem ajudante.
    pub helper: u8,
    /// Por que não há pente nenhum, quando não há.
    pub trouble: Trouble,
    /// As ventoinhas que dá para acelerar, na última medida.
    pub fan: Option<Fan>,
    /// Quantos LEDs há em cada pente encontrado.
    pub sticks: Vec<u8>,
    /// Quantas zonas de luz a placa de vídeo tem; 0, nenhuma que se controle.
    pub graphics: u8,
}

impl State {
    pub fn path() -> PathBuf {
        Config::folder().join("state.json")
    }

    pub fn load() -> State {
        std::fs::read_to_string(State::path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(Config::folder());
        let _ = std::fs::write(State::path(), serde_json::to_vec(self).unwrap_or_default());
    }
}
