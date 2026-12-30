//! A conversa entre o motor e o ajudante, que roda como administrador para alcançar as luzes da memória RAM e a velocidade das
//! ventoinhas. O combinado é o mais estreito possível: ele conta quantos LEDs há em cada pente, e daí em diante só aceita três
//! coisas, uma cor para cada LED, o quanto acelerar ou procurar os pentes de novo. Nunca um registro, um endereço ou uma
//! velocidade abaixo do normal.

use serde::{Deserialize, Serialize};

pub const PIPE: &str = r"\\.\pipe\KageRgbMemoria";
/// A tarefa do Windows que abre o ajudante sem perguntar de novo.
pub const TASK: &str = r"Kage RGB\Memoria";
pub const PROGRAM: &str = "kage-rgb-memory.exe";
pub const FOLDER: &str = "Kage RGB";

/// O combinado de agora. O motor ainda fala com um ajudante antigo: o da versão 1 só conhecia as luzes, e o da 2 não diz por que
/// não achou os pentes nem os procura de novo.
pub const VERSION: u8 = 3;
/// A partir de qual versão ele regula as ventoinhas.
pub const WITH_FANS: u8 = 2;
pub const HELLO: usize = 11;
/// O ajudante responde isto a cada quadro pintado; qualquer outra coisa quer dizer que ele não conseguiu.
pub const PAINTED: u8 = 1;
/// O pedido das ventoinhas: isto e o quanto acelerar, de 0 a 100. Um quadro tem sempre três bytes por LED: não se confundem.
pub const FANS: u8 = 2;
pub const FANS_ASK: usize = 2;
pub const FANS_ANSWER: usize = 5;
/// Procurar os pentes de novo: o ajudante responde com outra apresentação.
pub const AGAIN: [u8; 2] = [3, 0];

/// Por que não há pente nenhum.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Trouble {
    /// Não se sabe: o ajudante é antigo.
    #[default]
    Unknown,
    /// O driver que alcança a memória não está no PC.
    NoDriver,
    /// O driver está no PC, mas o Windows não o deixou abrir.
    Blocked,
    /// Outro programa não largou o canal da memória, ou ele falhou no meio.
    Busy,
    /// O canal responde, e nenhum pente tem um chip de luz conhecido.
    NoLight,
}

impl Trouble {
    const ALL: [Trouble; 5] = [Trouble::Unknown, Trouble::NoDriver, Trouble::Blocked, Trouble::Busy, Trouble::NoLight];
}

/// O que o ajudante manda assim que o motor chega: os LEDs de cada pente, até 8 pentes. Sem nenhum, o motivo vai no lugar do
/// primeiro.
pub fn hello(sticks: &[usize], trouble: Trouble) -> [u8; HELLO] {
    let mut out = [0; HELLO];
    out[0] = b'K';
    out[1] = VERSION;
    out[2] = sticks.len().min(8) as u8;
    for (to, leds) in out[3..].iter_mut().zip(sticks) {
        *to = *leds as u8;
    }
    if sticks.is_empty() {
        out[3] = trouble as u8;
    }
    out
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Hello {
    pub version: u8,
    /// Os LEDs de cada pente.
    pub sticks: Vec<u8>,
    /// Só vale sem pente nenhum.
    pub trouble: Trouble,
}

pub fn read_hello(bytes: &[u8]) -> Option<Hello> {
    let good = bytes.len() == HELLO && bytes[0] == b'K' && (1..=VERSION).contains(&bytes[1]) && bytes[2] <= 8;
    good.then(|| {
        let sticks = bytes[3..3 + usize::from(bytes[2])].to_vec();
        let trouble = if sticks.is_empty() { Trouble::ALL.get(usize::from(bytes[3])).copied().unwrap_or_default() } else { Trouble::Unknown };
        Hello { version: bytes[1], sticks, trouble }
    })
}

/// O giro e a temperatura do processador na última medida, ou nada se esta placa não deixa mexer.
pub fn fans_answer(seen: Option<(u16, u8)>) -> [u8; FANS_ANSWER] {
    let (rpm, heat) = seen.unwrap_or_default();
    let [low, high] = rpm.to_le_bytes();
    [FANS, u8::from(seen.is_some()), low, high, heat]
}

pub fn read_fans_answer(bytes: &[u8]) -> Option<Option<(u16, u8)>> {
    match bytes {
        [FANS, 0, ..] if bytes.len() == FANS_ANSWER => Some(None),
        [FANS, 1, low, high, heat] => Some(Some((u16::from_le_bytes([*low, *high]), *heat))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_apresentacao_vai_e_volta_e_a_estranha_e_recusada() {
        let read = |bytes: &[u8]| read_hello(bytes).map(|h| (h.version, h.sticks, h.trouble));
        assert_eq!(read(&hello(&[8, 8, 5], Trouble::Busy)), Some((VERSION, vec![8, 8, 5], Trouble::Unknown)));
        for trouble in Trouble::ALL {
            assert_eq!(read(&hello(&[], trouble)), Some((VERSION, vec![], trouble)));
        }
        let good = hello(&[8], Trouble::Unknown);
        let mut old = good;
        old[1] = 1;
        assert_eq!(read(&old), Some((1, vec![8], Trouble::Unknown)));
        // O da versão 2 deixa zero no lugar do motivo; um motivo do futuro é o mesmo que nenhum.
        let mut strange = hello(&[], Trouble::NoLight);
        strange[3] = 200;
        assert_eq!(read(&strange), Some((VERSION, vec![], Trouble::Unknown)));
        for (at, value) in [(0, b'X'), (1, VERSION + 1), (1, 0), (2, 9)] {
            let mut bad = good;
            bad[at] = value;
            assert_eq!(read_hello(&bad), None);
        }
        assert_eq!(read_hello(&good[..5]), None);
    }

    #[test]
    fn a_medida_das_ventoinhas_vai_e_volta() {
        for seen in [None, Some((902, 58)), Some((2304, 54)), Some((0, 0))] {
            assert_eq!(read_fans_answer(&fans_answer(seen)), Some(seen));
        }
        assert_eq!(read_fans_answer(&[PAINTED]), None);
        assert_eq!(read_fans_answer(&[FANS, 1, 0]), None);
        assert!(FANS_ASK % 3 != 0 && AGAIN.len() % 3 != 0, "um pedido não pode ter o tamanho de um quadro");
        assert_ne!(AGAIN[0], FANS);
    }
}
