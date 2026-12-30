//! O chip de luz da ENE que vem em muitos pentes de memória (Asgard, Geil, T-Force, G.Skill). Um por pente.
//!
//! Aqui só há cor. O comando que grava na memória dele (0xAA no registrador de aplicar) não existe de propósito.

use std::time::Duration;

use crate::smbus::{Fault, LIGHTS, SmBus};

const NAME: u16 = 0x1000;
const CONFIG: u16 = 0x1C00;
/// 1: as cores vêm do programa; 0: do efeito guardado no chip.
const DIRECT: u16 = 0x8020;
const APPLY: u16 = 0x80A0;
const SLOT: u16 = 0x80F8;
const ADDRESS: u16 = 0x80F9;
/// Onde todos os pentes acordam, com o mesmo endereço, até alguém os separar.
const SHARED: u8 = 0x77;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Stick {
    pub address: u8,
    /// "AUDA0-E6K5-0101"
    pub name: String,
    pub leds: usize,
    colors: u16,
}

/// O registrador vai com os bytes trocados.
fn point(bus: &SmBus, address: u8, register: u16) -> Result<(), Fault> {
    bus.write_word(address, 0x00, register.swap_bytes())
}

fn get(bus: &SmBus, address: u8, register: u16) -> Result<u8, Fault> {
    point(bus, address, register)?;
    bus.read(address, 0x81)
}

fn set(bus: &SmBus, address: u8, register: u16, value: u8) -> Result<(), Fault> {
    point(bus, address, register)?;
    bus.write(address, 0x01, value)
}

/// A assinatura do chip: os comandos 0xA0 a 0xAF devolvem 0 a 15. Só leitura.
pub fn is_light(bus: &SmBus, address: u8) -> bool {
    (0xA0..=0xAF).all(|c| bus.read(address, c) == Ok(c - 0xA0))
}

fn describe(bus: &SmBus, address: u8) -> Result<Stick, Fault> {
    let name: Vec<u8> = (0..16).map(|i| get(bus, address, NAME + i)).collect::<Result<_, _>>()?;
    let name: String = name.into_iter().take_while(|b| b.is_ascii_graphic()).map(char::from).collect();
    let colors = if name.starts_with("DIMM_LED") { 0x8000 } else { 0x8100 };
    // Nome desconhecido: fica com zero LED e ninguém escreve nele.
    let known = name.starts_with("DIMM_LED-") || name.starts_with("AUDA0-");
    let leds = if known { usize::from(get(bus, address, CONFIG + 2)?).min(10) } else { 0 };
    Ok(Stick { address, name, leds, colors })
}

/// Acha os pentes. Se ainda estiverem todos no mesmo endereço, dá um para cada, como os programas dos fabricantes fazem: isso
/// dura até desligar o PC.
pub fn sticks(bus: &SmBus) -> Result<Vec<Stick>, Fault> {
    bus.hold(|bus| {
        for slot in 0..8 {
            if !is_light(bus, SHARED) {
                break;
            }
            let Some(free) = LIGHTS.into_iter().filter(|a| *a != SHARED).find(|a| bus.receive(*a) == Err(Fault::Silent)) else { break };
            set(bus, SHARED, SLOT, slot)?;
            set(bus, SHARED, ADDRESS, free << 1)?;
            // O pente leva um instante para atender no endereço novo.
            std::thread::sleep(Duration::from_millis(1));
        }
        LIGHTS.into_iter().filter(|a| is_light(bus, *a)).map(|a| describe(bus, a)).collect()
    })
}

/// Um degrau só não se vê numa cor clara; perto do escuro, sim. O que se pula aqui sai no próximo quadro, porque a conta é sempre
/// contra o que o pente já tem.
fn visible(old: u8, new: u8) -> bool {
    old != new && (old.abs_diff(new) > 1 || new < 24 || old < 24)
}

impl Stick {
    /// Passa a obedecer às cores mandadas por `paint`, ou volta ao efeito do próprio chip.
    pub fn take(&self, bus: &SmBus, on: bool) -> Result<(), Fault> {
        bus.hold(|bus| {
            set(bus, self.address, DIRECT, u8::from(on))?;
            set(bus, self.address, APPLY, 1)
        })
    }

    /// Se o pente voltou ao efeito do próprio chip, por um soluço de energia ou por outro programa, retoma as cores daqui.
    pub fn keep(&self, bus: &SmBus) -> Result<(), Fault> {
        let direct = bus.hold(|bus| get(bus, self.address, DIRECT))?;
        if direct == 1 { Ok(()) } else { self.take(bus, true) }
    }

    /// Pinta os LEDs que mudaram desde `before`; sem ele, pinta todos. `now` sai com o que o pente ficou mostrando.
    pub fn paint(&self, bus: &SmBus, colors: &[[u8; 3]], before: Option<&[[u8; 3]]>, now: &mut [[u8; 3]]) -> Result<(), Fault> {
        let old = |i: usize| before.and_then(|b| b.get(i)).copied();
        let changed = |i: usize| old(i).is_none_or(|old| old.iter().zip(&colors[i]).any(|(a, b)| visible(*a, *b)));
        let count = colors.len().min(self.leds).min(now.len());
        for i in 0..count {
            now[i] = if changed(i) { colors[i] } else { old(i).unwrap_or(colors[i]) };
        }
        if !(0..count).any(changed) {
            return Ok(());
        }
        bus.hold(|bus| {
            for i in (0..count).filter(|i| changed(*i)) {
                let [r, g, b] = colors[i];
                point(bus, self.address, self.colors + 3 * i as u16)?;
                // Vermelho, azul e verde, nesta ordem.
                bus.write_block(self.address, 0x03, &[r, b, g])?;
            }
            Ok(())
        })
    }
}
