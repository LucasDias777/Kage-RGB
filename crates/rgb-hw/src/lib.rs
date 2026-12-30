//! A conversa com o chip de luz da placa-mãe: ITE 5702 (Gigabyte, RGB Fusion 2.0), por USB. Não precisa de driver nem de administrador.
//!
//! Só saem daqui os comandos de cor, de quadro e de identificação. O que grava na memória do chip (0x5E) não existe neste
//! programa de propósito: ela gasta a cada gravação.

pub mod ene;
pub mod fan;
mod hid;
pub mod packet;
pub mod pny;
pub mod sense;
pub mod smbus;

pub use hid::Hid;
use packet::Packet;

pub const VENDOR: u16 = 0x048D;
pub const PRODUCT: u16 = 0x5702;

#[derive(Debug)]
pub enum Error {
    /// O chip não está no PC, ou o Windows não deixou abrir.
    Missing,
    /// O comando não chegou: código do Windows.
    Refused(u32),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Missing => write!(f, "controlador de luz não encontrado"),
            Error::Refused(code) => write!(f, "o controlador recusou o comando (erro {code})"),
        }
    }
}

impl std::error::Error for Error {}

/// Em que posição vai cada cor (vermelho, verde, azul) nos três bytes de um LED.
pub type Order = [usize; 3];

#[derive(Clone, PartialEq, Debug)]
pub struct Info {
    /// "IT5702-GIGABYTE V2.0.10.0"
    pub name: String,
    /// A ordem das cores de cada conector de fita.
    pub order: [Order; 2],
    /// O código de quantidade de LEDs que estava no chip.
    pub leds: u8,
}

pub struct Board {
    hid: Hid,
    pub info: Info,
    /// O último quadro de cada fita: só vai pelo USB o pedaço que mudou.
    sent: [Vec<u8>; 2],
}

impl Board {
    pub fn open() -> Result<Board, Error> {
        let hid = Hid::open(VENDOR, PRODUCT, 0xFF89, 0x00CC, packet::SIZE as u16).ok_or(Error::Missing)?;
        hid.send(&packet::identify())?;
        let info = packet::read_info(&hid.read(packet::REPORT)?);
        Ok(Board { hid, info, sent: [Vec::new(), Vec::new()] })
    }

    fn send(&self, p: Packet) -> Result<(), Error> {
        self.hid.send(&p)
    }

    /// Cor parada nas saídas da máscara (um bit por saída, 0 a 7). O chip a mantém sozinho, sem programa aberto.
    pub fn hold(&self, outputs: u8, rgb: [u8; 3]) -> Result<(), Error> {
        for output in (0..8).filter(|o| outputs & 1 << o != 0) {
            self.send(packet::hold(output, rgb))?;
        }
        self.send(packet::apply(outputs))
    }

    /// Quais conectores de fita passam a mostrar os quadros mandados por `frame`; os outros voltam a obedecer a `hold`.
    pub fn direct(&mut self, strips: [bool; 2]) -> Result<(), Error> {
        for (sent, on) in self.sent.iter_mut().zip(strips) {
            if !on {
                sent.clear();
            }
        }
        self.send(packet::direct(strips))
    }

    pub fn led_counts(&self, counts: [usize; 2]) -> Result<(), Error> {
        self.send(packet::led_counts(counts))
    }

    /// Pinta uma fita. `leds` já vem na ordem de cor do conector.
    pub fn frame(&mut self, strip: usize, leds: &[u8]) -> Result<(), Error> {
        let old = &self.sent[strip];
        let same = old.len() == leds.len();
        for (n, part) in leds.chunks(packet::FRAME).enumerate() {
            let at = n * packet::FRAME;
            if !same || old[at..at + part.len()] != *part {
                self.hid.send(&packet::frame(strip, at, part))?;
            }
        }
        self.sent[strip].clear();
        self.sent[strip].extend_from_slice(leds);
        Ok(())
    }

    /// Esquece o que já foi mandado: o próximo quadro vai inteiro.
    pub fn forget(&mut self) {
        self.sent.iter_mut().for_each(Vec::clear);
    }
}
