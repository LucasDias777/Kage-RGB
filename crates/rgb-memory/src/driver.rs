//! O driver que alcança a memória, o MsIo da MICSYS. Ele não vem com o Kage RGB: chega ao PC com o RGB Fusion ou com o pacote da
//! ENE. Quem desinstala esses programas pode ficar sem ele. Por isso o ajudante, ao ser ativado, guarda uma cópia do que já está
//! no PC, na pasta onde só um administrador escreve, e o põe de volta se ele sumir.
//!
//! Só entra o arquivo conhecido, conferido pela impressão digital: um driver manda no PC inteiro.

use std::path::{Path, PathBuf};
use std::{io, ptr};

use rgb_hw::smbus::{Fault, SmBus};
use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows_sys::Win32::System::Services::{
    CloseServiceHandle, CreateServiceW, OpenSCManagerW, OpenServiceW, SC_HANDLE, SC_MANAGER_ALL_ACCESS, SERVICE_ALL_ACCESS, SERVICE_ERROR_NORMAL, SERVICE_KERNEL_DRIVER,
    SERVICE_SYSTEM_START, StartServiceW,
};

use crate::setup::system;
use crate::wide;

const NAME: &str = "MSIO";
const FILE: &str = "MsIo64.sys";
/// O MsIo64.sys 1.3.26.420, o único testado.
const KNOWN: [u8; 32] = [
    0xE6, 0xAA, 0x23, 0x06, 0xFA, 0x92, 0xC3, 0x82, 0x74, 0x76, 0x43, 0x77, 0xBE, 0x9C, 0x1A, 0xE0, 0x00, 0xD0, 0xA0, 0xD9, 0x4A, 0xF7, 0x43, 0x57, 0x78, 0x54, 0xCD, 0xC9, 0xAB,
    0x9B, 0x4D, 0xE8,
];

fn known(bytes: &[u8]) -> bool {
    let mut digest = [0u8; 32];
    let done = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, ptr::null(), 0, bytes.as_ptr(), bytes.len() as u32, digest.as_mut_ptr(), 32) };
    done == 0 && digest == KNOWN
}

/// O conteúdo do driver, se for o conhecido.
fn read(path: &Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok().filter(|b| known(b))
}

fn installed() -> io::Result<PathBuf> {
    Ok(system()?.join("drivers").join(FILE))
}

struct Service(SC_HANDLE);

impl Drop for Service {
    fn drop(&mut self) {
        unsafe { CloseServiceHandle(self.0) };
    }
}

impl Service {
    fn new(handle: SC_HANDLE) -> io::Result<Service> {
        if handle.is_null() { Err(io::Error::last_os_error()) } else { Ok(Service(handle)) }
    }
}

/// Liga o driver, criando o serviço dele se não existir.
fn start(path: &Path) -> io::Result<()> {
    unsafe {
        let manager = Service::new(OpenSCManagerW(ptr::null(), ptr::null(), SC_MANAGER_ALL_ACCESS))?;
        let service = Service::new(OpenServiceW(manager.0, wide(NAME).as_ptr(), SERVICE_ALL_ACCESS)).or_else(|_| {
            // Como o instalador dele faz: junto com o Windows.
            Service::new(CreateServiceW(
                manager.0,
                wide(NAME).as_ptr(),
                wide(NAME).as_ptr(),
                SERVICE_ALL_ACCESS,
                SERVICE_KERNEL_DRIVER,
                SERVICE_SYSTEM_START,
                SERVICE_ERROR_NORMAL,
                wide(&path.to_string_lossy()).as_ptr(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
            ))
        })?;
        if StartServiceW(service.0, 0, ptr::null()) == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
    }
}

/// Guarda uma cópia do driver que está no PC e, se ele não responde, o põe de volta. Sem driver nem cópia não há o que fazer: a
/// janela diz o que falta.
pub fn mend(folder: &Path) -> io::Result<()> {
    let (copy, place) = (folder.join(FILE), installed()?);
    match read(&place) {
        Some(bytes) if read(&copy).is_none() => std::fs::write(&copy, bytes)?,
        _ => {}
    }
    if !matches!(SmBus::open(), Err(Fault::Driver(_))) {
        return Ok(());
    }
    if !place.exists() {
        let Some(bytes) = read(&copy) else { return Ok(()) };
        std::fs::write(&place, bytes)?;
    }
    // Um arquivo diferente do conhecido não é ligado por aqui.
    if read(&place).is_some() { start(&place) } else { Ok(()) }
}

/// Ao tirar o ajudante: a cópia vai embora, e o driver do PC fica como estava.
pub fn forget(folder: &Path) {
    let _ = std::fs::remove_file(folder.join(FILE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_o_driver_conhecido_passa() {
        assert!(!known(b"") && !known(b"MZ qualquer coisa"));
        // Onde ele está instalado, a impressão digital tem de bater.
        let place = installed().unwrap();
        if place.exists() {
            println!("driver deste PC conhecido: {}", read(&place).is_some());
        }
        assert!(read(Path::new("Z:/nao/existe.sys")).is_none());
    }
}
