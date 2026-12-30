//! O canal da memória (SMBus) numa placa AMD, pelo driver MsIo da MICSYS, que o RGB Fusion e o pacote da ENE instalam.
//!
//! Só funciona em programa com permissão de administrador: o próprio driver confere. Ele também só deixa passar as portas do
//! SMBus. E este módulo aperta mais: nada aqui fala com um endereço fora de `LIGHTS`. O chip que guarda a identidade de cada
//! pente mora em 0x50 a 0x57, e a proteção dele em 0x30 a 0x37: uma escrita errada ali estraga a memória.

use std::ptr;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE, INVALID_HANDLE_VALUE, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Threading::{
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateMutexW, CreateWaitableTimerExW, ReleaseMutex, SetWaitableTimer, TIMER_ALL_ACCESS, WaitForSingleObject,
};

/// Os endereços em que o chip de luz dos pentes pode estar: a ENE separa os pentes a partir de 0x39, e outros programas, a
/// partir de 0x70.
pub const LIGHTS: [u8; 13] = [0x39, 0x3A, 0x3B, 0x3C, 0x3D, 0x70, 0x71, 0x72, 0x73, 0x74, 0x75, 0x76, 0x77];

const READ_PORT: u32 = 0x8010_2050;
const WRITE_PORT: u32 = 0x8010_2054;
/// Onde o SMBus fica nos chipsets AMD desde o AM4.
const BASE: u16 = 0x0B00;
const STATUS: u16 = BASE;
const CONTROL: u16 = BASE + 2;
const COMMAND: u16 = BASE + 3;
const ADDRESS: u16 = BASE + 4;
const DATA0: u16 = BASE + 5;
const DATA1: u16 = BASE + 6;
const BLOCK: u16 = BASE + 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// O driver não está instalado, ou o programa está sem administrador (código do Windows).
    Driver(u32),
    /// Outro programa não largou o canal.
    Busy,
    /// Ninguém respondeu neste endereço.
    Silent,
    /// O canal falhou no meio: colisão ou erro elétrico.
    Bus(u8),
    /// Endereço fora da lista: o pedido nem sai daqui.
    Forbidden(u8),
}

pub struct SmBus {
    driver: HANDLE,
    /// A mesma trava que os outros programas de placa-mãe usam para não falarem ao mesmo tempo.
    turn: HANDLE,
    /// Relógio fino do Windows, para dormir frações de milissegundo.
    timer: HANDLE,
}

unsafe impl Send for SmBus {}

impl Drop for SmBus {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.driver);
            CloseHandle(self.turn);
            CloseHandle(self.timer);
        }
    }
}

enum Kind<'a> {
    ReceiveByte,
    ReadByte(u8),
    WriteByte(u8, u8),
    WriteWord(u8, u16),
    WriteBlock(u8, &'a [u8]),
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

impl SmBus {
    pub fn open() -> Result<SmBus, Fault> {
        unsafe {
            let driver = CreateFileW(wide(r"\\.\MsIo").as_ptr(), GENERIC_READ | GENERIC_WRITE, 0, ptr::null(), OPEN_EXISTING, 0, ptr::null_mut());
            if driver == INVALID_HANDLE_VALUE {
                return Err(Fault::Driver(GetLastError()));
            }
            let turn = CreateMutexW(ptr::null(), 0, wide(r"Global\Access_SMBUS.HTP.Method").as_ptr());
            let timer = CreateWaitableTimerExW(ptr::null(), ptr::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
            let bus = SmBus { driver, turn, timer };
            if bus.turn.is_null() || bus.timer.is_null() {
                return Err(Fault::Driver(GetLastError()));
            }
            // Um canal que só responde 0xFF não existe nesta placa.
            if bus.input(STATUS)? == 0xFF { Err(Fault::Bus(0xFF)) } else { Ok(bus) }
        }
    }

    fn port(&self, code: u32, port: u16, value: u8) -> Result<u8, Fault> {
        // Porta (2 bytes), valor (4) e tamanho (1), sem folga entre eles.
        let mut ask = [0u8; 7];
        ask[..2].copy_from_slice(&port.to_le_bytes());
        ask[2] = value;
        ask[6] = 1;
        let (mut answer, mut got) = ([0u8; 4], 0);
        let ok = unsafe { DeviceIoControl(self.driver, code, ask.as_ptr().cast(), 7, answer.as_mut_ptr().cast(), 4, &mut got, ptr::null_mut()) };
        if ok == 0 { Err(Fault::Driver(unsafe { GetLastError() })) } else { Ok(answer[0]) }
    }

    fn input(&self, port: u16) -> Result<u8, Fault> {
        self.port(READ_PORT, port, 0)
    }

    fn output(&self, port: u16, value: u8) -> Result<(), Fault> {
        self.port(WRITE_PORT, port, value).map(drop)
    }

    /// Faz `work` com a vez garantida entre os programas.
    pub fn hold<T>(&self, work: impl FnOnce(&SmBus) -> Result<T, Fault>) -> Result<T, Fault> {
        let got = unsafe { WaitForSingleObject(self.turn, 200) };
        if got != WAIT_OBJECT_0 && got != WAIT_ABANDONED {
            return Err(Fault::Busy);
        }
        let result = work(self);
        unsafe { ReleaseMutex(self.turn) };
        result
    }

    fn nap(&self) {
        // Em pedaços de 100 ns; negativo é "daqui a".
        let wait = -3_000i64;
        unsafe {
            if SetWaitableTimer(self.timer, &wait, 0, None, ptr::null(), 0) != 0 {
                WaitForSingleObject(self.timer, 5);
            }
        }
    }

    fn transfer(&self, address: u8, kind: Kind) -> Result<u8, Fault> {
        if !LIGHTS.contains(&address) {
            return Err(Fault::Forbidden(address));
        }
        // Sobras da conversa anterior.
        let left = self.input(STATUS)?;
        if left & 1 != 0 {
            return Err(Fault::Busy);
        }
        if left != 0 {
            self.output(STATUS, left)?;
        }
        let reading = matches!(kind, Kind::ReceiveByte | Kind::ReadByte(_));
        self.output(ADDRESS, address << 1 | u8::from(reading))?;
        let protocol = match kind {
            Kind::ReceiveByte => 0x04,
            Kind::ReadByte(command) => {
                self.output(COMMAND, command)?;
                0x08
            }
            Kind::WriteByte(command, value) => {
                self.output(COMMAND, command)?;
                self.output(DATA0, value)?;
                0x08
            }
            Kind::WriteWord(command, value) => {
                self.output(COMMAND, command)?;
                self.output(DATA0, value as u8)?;
                self.output(DATA1, (value >> 8) as u8)?;
                0x0C
            }
            Kind::WriteBlock(command, bytes) => {
                self.output(COMMAND, command)?;
                self.output(DATA0, bytes.len() as u8)?;
                // Ler o controle volta o bloco ao primeiro byte.
                self.input(CONTROL)?;
                for byte in bytes {
                    self.output(BLOCK, *byte)?;
                }
                0x14
            }
        };
        self.output(CONTROL, protocol)?;
        self.output(CONTROL, protocol | 0x40)?;
        // Um pedido leva de 0,3 a 0,6 ms no fio: dormir esse tempo, em vez de perguntar sem parar, poupa um núcleo inteiro.
        let began = Instant::now();
        self.nap();
        // Ao acordar falta quase nada: insiste um instante antes de dormir de novo, porque cada cochilo custa meio milissegundo.
        let mut patience = 60;
        let status = loop {
            let status = self.input(STATUS)?;
            if status & 1 == 0 && status != 0 {
                break status;
            }
            if began.elapsed() > Duration::from_millis(25) {
                break status | 0x10;
            }
            if patience > 0 {
                patience -= 1;
                std::hint::spin_loop();
            } else {
                self.nap();
            }
        };
        let value = if reading && status & 0x1C == 0 { self.input(DATA0)? } else { 0 };
        self.output(STATUS, status & 0x1E)?;
        match status & 0x1C {
            0 => Ok(value),
            4 => Err(Fault::Silent),
            other => Err(Fault::Bus(other)),
        }
    }

    pub fn receive(&self, address: u8) -> Result<u8, Fault> {
        self.transfer(address, Kind::ReceiveByte)
    }

    pub fn read(&self, address: u8, command: u8) -> Result<u8, Fault> {
        self.transfer(address, Kind::ReadByte(command))
    }

    pub fn write(&self, address: u8, command: u8, value: u8) -> Result<(), Fault> {
        self.transfer(address, Kind::WriteByte(command, value)).map(drop)
    }

    pub fn write_word(&self, address: u8, command: u8, value: u16) -> Result<(), Fault> {
        self.transfer(address, Kind::WriteWord(command, value)).map(drop)
    }

    pub fn write_block(&self, address: u8, command: u8, bytes: &[u8]) -> Result<(), Fault> {
        debug_assert!((1..=32).contains(&bytes.len()));
        self.transfer(address, Kind::WriteBlock(command, bytes)).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_identidade_e_a_protecao_dos_pentes_ficam_de_fora() {
        assert!(LIGHTS.iter().all(|a| !(0x30..=0x37).contains(a) && !(0x50..=0x57).contains(a) && !(0x18..=0x1F).contains(a)));
    }
}
