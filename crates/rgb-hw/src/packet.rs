//! As mensagens de 64 bytes do ITE 5702. Conferidas com o que o RGB Fusion 3.26 manda à mesma placa.

use crate::{Info, Order};

pub const SIZE: usize = 64;
pub const REPORT: u8 = 0xCC;
/// Quantos bytes de cor cabem numa mensagem de quadro: 19 LEDs.
pub const FRAME: usize = 57;

pub type Packet = [u8; SIZE];

fn start(command: u8, rest: &[u8]) -> Packet {
    let mut p = [0; SIZE];
    p[0] = REPORT;
    p[1] = command;
    p[2..2 + rest.len()].copy_from_slice(rest);
    p
}

pub fn identify() -> Packet {
    start(0x60, &[])
}

/// Cor parada numa saída, com o brilho máximo do chip: o brilho da pessoa já vem na cor.
pub fn hold(output: u8, [r, g, b]: [u8; 3]) -> Packet {
    let mut p = start(0x20 + (output & 7), &(1u32 << (output & 7)).to_le_bytes());
    p[11] = 1;
    p[12] = 100;
    p[14..17].copy_from_slice(&[b, g, r]);
    p
}

pub fn apply(outputs: u8) -> Packet {
    start(0x28, &[outputs])
}

pub fn direct(strips: [bool; 2]) -> Packet {
    start(0x32, &[u8::from(strips[0]) | u8::from(strips[1]) << 1])
}

/// O chip só conhece cinco tamanhos: escolhe o menor em que a fita cabe.
fn count_code(leds: usize) -> u8 {
    [32, 64, 256, 512].iter().position(|top| leds <= *top).unwrap_or(4) as u8
}

pub fn led_counts([first, second]: [usize; 2]) -> Packet {
    start(0x34, &[count_code(first) | count_code(second) << 4])
}

pub fn frame(strip: usize, at: usize, part: &[u8]) -> Packet {
    let part = &part[..part.len().min(FRAME)];
    let mut p = start(0x58 + (strip as u8 & 1), &[at as u8, (at >> 8) as u8, part.len() as u8]);
    p[5..5 + part.len()].copy_from_slice(part);
    p
}

pub fn read_info(p: &Packet) -> Info {
    let name: String = p[12..40].iter().take_while(|b| **b != 0).filter(|b| b.is_ascii_graphic() || **b == b' ').map(|b| *b as char).collect();
    // Azul, verde e vermelho, nesta ordem. Sem uma ordem que faça sentido, vale a mais comum das fitas (verde, vermelho, azul).
    let order = |at: usize| -> Order {
        let o = [usize::from(p[at + 2]), usize::from(p[at + 1]), usize::from(p[at])];
        let mut seen = o;
        seen.sort_unstable();
        if seen == [0, 1, 2] { o } else { [1, 0, 2] }
    };
    Info { name, order: [order(44), order(48)], leds: p[8] }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
    }

    /// A resposta de verdade da B550M AORUS ELITE.
    const REPLY: &str = "CC01000702000A00000000004954353730322D47494741425954452056322E302E31302E30000000000102000200010002010000000102000001025700000000";

    #[test]
    fn le_a_identificacao_da_placa() {
        let info = read_info(&hex(REPLY).try_into().unwrap());
        assert_eq!(info.name, "IT5702-GIGABYTE V2.0.10.0");
        assert_eq!(info.order, [[1, 0, 2], [0, 1, 2]]);
        assert_eq!(info.leds, 0);
    }

    #[test]
    fn identificacao_estranha_nao_derruba() {
        assert_eq!(read_info(&[0xFF; SIZE]).order, [[1, 0, 2]; 2]);
        assert_eq!(read_info(&[0; SIZE]).name, "");
    }

    #[test]
    fn a_cor_parada_tem_o_formato_do_rgb_fusion() {
        // O dele, gravado ao abrir: laranja (FF2100) a 90% em todas as saídas. O nosso é uma saída por vez, a 100%.
        let dele = hex("CC20FF0000000000000000015A000021FF00");
        let nosso = hold(0, [0xFF, 0x21, 0x00]);
        assert_eq!((nosso[0], nosso[1], nosso[2]), (0xCC, 0x20, 1));
        assert_eq!(nosso[11], dele[11]);
        assert_eq!(nosso[12], 100);
        assert_eq!(nosso[13..18], dele[13..18]);
        assert_eq!(hold(6, [1, 2, 3])[1..3], [0x26, 0x40]);
    }

    #[test]
    fn os_comandos_curtos_sao_os_mesmos() {
        assert_eq!(apply(0xFF)[..4], hex("CC28FF00"));
        assert_eq!(direct([false, false])[..4], hex("CC320000"));
        assert_eq!(direct([true, true])[2], 3);
        assert_eq!(direct([false, true])[2], 2);
        assert_eq!(led_counts([32, 32])[..4], hex("CC340000"));
        assert_eq!(led_counts([33, 300])[2], 0x31);
        assert_eq!(led_counts([65, 1000])[2], 0x42);
    }

    #[test]
    fn o_quadro_leva_a_posicao_e_nunca_passa_do_tamanho() {
        let p = frame(1, 285, &[7; 20]);
        assert_eq!(p[..5], [0xCC, 0x59, 29, 1, 20]);
        assert_eq!((p[5], p[24], p[25]), (7, 7, 0));
        assert_eq!(frame(0, 0, &[9; 200])[4], 57);
        assert_eq!(frame(0, 0, &[9; 200])[62..], [0, 0]);
    }

    #[test]
    fn nenhum_comando_grava_na_memoria_do_chip() {
        let todos = [identify(), hold(7, [1; 3]), apply(0xFF), direct([true; 2]), led_counts([1; 2]), frame(0, 0, &[1]), frame(1, 0, &[1])];
        assert!(todos.iter().all(|p| p[0] == REPORT && p[1] != 0x5E));
    }
}
