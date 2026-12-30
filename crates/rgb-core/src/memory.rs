//! A conversa entre o motor e o ajudante, que roda como administrador para alcançar as luzes da memória RAM e a velocidade das
//! ventoinhas. O combinado é o mais estreito possível: ele conta quantos LEDs há em cada pente, e daí em diante só aceita duas
//! coisas, uma cor para cada LED ou o quanto acelerar. Nunca um registro, um endereço ou uma velocidade abaixo do normal.

pub const PIPE: &str = r"\\.\pipe\KageRgbMemoria";
/// A tarefa do Windows que abre o ajudante sem perguntar de novo.
pub const TASK: &str = r"Kage RGB\Memoria";
pub const PROGRAM: &str = "kage-rgb-memory.exe";
pub const FOLDER: &str = "Kage RGB";

/// O combinado de agora. O da versão 1 só conhecia as luzes: o motor ainda fala com um ajudante assim, sem as ventoinhas.
pub const VERSION: u8 = 2;
pub const HELLO: usize = 11;
/// O ajudante responde isto a cada quadro pintado; qualquer outra coisa quer dizer que ele não conseguiu.
pub const PAINTED: u8 = 1;
/// O pedido das ventoinhas: isto e o quanto acelerar, de 0 a 100. Um quadro tem sempre três bytes por LED: não se confundem.
pub const FANS: u8 = 2;
pub const FANS_ASK: usize = 2;
pub const FANS_ANSWER: usize = 5;

/// O que o ajudante manda assim que o motor chega: os LEDs de cada pente, até 8 pentes.
pub fn hello(sticks: &[usize]) -> [u8; HELLO] {
    let mut out = [0; HELLO];
    out[0] = b'K';
    out[1] = VERSION;
    out[2] = sticks.len().min(8) as u8;
    for (to, leds) in out[3..].iter_mut().zip(sticks) {
        *to = *leds as u8;
    }
    out
}

/// A versão do ajudante e os LEDs de cada pente.
pub fn read_hello(bytes: &[u8]) -> Option<(u8, Vec<u8>)> {
    let good = bytes.len() == HELLO && bytes[0] == b'K' && (1..=VERSION).contains(&bytes[1]) && bytes[2] <= 8;
    good.then(|| (bytes[1], bytes[3..3 + usize::from(bytes[2])].to_vec()))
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
        assert_eq!(read_hello(&hello(&[8, 8, 5])), Some((VERSION, vec![8, 8, 5])));
        assert_eq!(read_hello(&hello(&[])), Some((VERSION, vec![])));
        let good = hello(&[8]);
        let mut old = good;
        old[1] = 1;
        assert_eq!(read_hello(&old), Some((1, vec![8])));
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
        assert_ne!(FANS_ASK % 3, 0, "um pedido não pode ter o tamanho de um quadro");
    }
}
