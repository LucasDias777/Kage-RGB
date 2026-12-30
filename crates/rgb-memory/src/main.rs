//! O ajudante. As luzes da memória RAM e a velocidade das ventoinhas só respondem a um programa com administrador, e o Kage RGB
//! inteiro não precisa ser um: só este pedaço, que recebe do motor as cores e o quanto acelerar.
//!
//! `install` e `remove` pedem o "Sim" do Windows uma vez. Sem argumento, ele atende o motor e se fecha quando o motor sai.

#![windows_subsystem = "windows"]

mod cool;
mod driver;
mod setup;

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use std::{mem, process, ptr};

use cool::Cool;
use rgb_core::memory::{AGAIN, FANS, FANS_ASK, PAINTED, PIPE, Trouble, fans_answer, hello};
use rgb_hw::ene::{self, Stick};
use rgb_hw::smbus::{Fault, SmBus};
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, ERROR_PIPE_CONNECTED, GetLastError, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_MESSAGE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_MESSAGE, PIPE_WAIT,
};

/// Quem pode falar com o ajudante: o sistema, os administradores e quem está sentado no PC. Nada pela rede.
const WHO: &str = "D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;GRGW;;;IU)S:(ML;;NW;;;ME)";
/// Sem motor por este tempo, o ajudante se fecha.
const ALONE: u32 = 15;
/// De quanto em quanto tempo a pintura vai inteira, para consertar um LED que tenha perdido a cor.
const WHOLE: Duration = Duration::from_secs(6);

/// Segundos sem ninguém conectado.
static WAITING: AtomicU32 = AtomicU32::new(0);
const BUSY: u32 = u32::MAX;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("install") => process::exit(i32::from(setup::install().is_err())),
        Some("remove") => process::exit(i32::from(setup::remove().is_err())),
        Some(_) => process::exit(2),
        None => serve(),
    }
}

fn serve() {
    let Some(pipe) = open_pipe() else { return };
    let cool = Cool::start();
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let waited = WAITING.try_update(Ordering::Relaxed, Ordering::Relaxed, |w| (w != BUSY).then_some(w + 1));
            if waited.is_ok_and(|w| w > ALONE) {
                process::exit(0);
            }
        }
    });
    loop {
        WAITING.store(0, Ordering::Relaxed);
        let joined = unsafe { ConnectNamedPipe(pipe, ptr::null_mut()) } != 0 || unsafe { GetLastError() } == ERROR_PIPE_CONNECTED;
        if joined {
            WAITING.store(BUSY, Ordering::Relaxed);
            cool.arrived();
            attend(pipe, &cool);
            cool.left();
        }
        unsafe { DisconnectNamedPipe(pipe) };
    }
}

fn open_pipe() -> Option<HANDLE> {
    unsafe {
        let mut security = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, ..mem::zeroed() };
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(wide(WHO).as_ptr(), SDDL_REVISION_1, &mut security.lpSecurityDescriptor, ptr::null_mut()) == 0 {
            return None;
        }
        let pipe = CreateNamedPipeW(
            wide(PIPE).as_ptr(),
            PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            1024,
            1024,
            0,
            &security,
        );
        (pipe != INVALID_HANDLE_VALUE).then_some(pipe)
    }
}

fn say(pipe: HANDLE, bytes: &[u8]) -> bool {
    let mut sent = 0;
    unsafe { WriteFile(pipe, bytes.as_ptr(), bytes.len() as u32, &mut sent, ptr::null_mut()) != 0 }
}

/// Os pentes com luz, prontos para obedecer às cores daqui, ou por que não há nenhum.
fn find() -> Result<(SmBus, Vec<Stick>), Trouble> {
    let why = |fault| match fault {
        Fault::Driver(ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) => Trouble::NoDriver,
        Fault::Driver(_) => Trouble::Blocked,
        _ => Trouble::Busy,
    };
    let bus = SmBus::open().map_err(why)?;
    let sticks: Vec<Stick> = ene::sticks(&bus).map_err(why)?.into_iter().filter(|s| s.leds > 0).collect();
    if sticks.is_empty() {
        return Err(Trouble::NoLight);
    }
    sticks.iter().try_for_each(|s| s.take(&bus, true)).map_err(why)?;
    Ok((bus, sticks))
}

/// Atende um motor até ele sair ou mandar algo fora do combinado.
fn attend(pipe: HANDLE, cool: &Cool) {
    let introduce = |found: &Result<(SmBus, Vec<Stick>), Trouble>| match found {
        Ok((_, sticks)) => hello(&sticks.iter().map(|s| s.leds).collect::<Vec<_>>(), Trouble::Unknown),
        Err(trouble) => hello(&[], *trouble),
    };
    let mut found = find();
    if !say(pipe, &introduce(&found)) {
        return;
    }
    let (mut before, mut whole) = (None::<Vec<[u8; 3]>>, Instant::now());
    let mut bytes = [0u8; 512];
    loop {
        let mut got = 0;
        let read = unsafe { ReadFile(pipe, bytes.as_mut_ptr(), bytes.len() as u32, &mut got, ptr::null_mut()) };
        if read == 0 {
            return;
        }
        if got as usize == FANS_ASK && bytes[0] == FANS {
            if !say(pipe, &fans_answer(cool.ask(bytes[1]))) {
                return;
            }
            continue;
        }
        if bytes[..got as usize] == AGAIN {
            // O canal de antes é solto primeiro: aberto duas vezes, ele esperaria por si mesmo.
            drop(std::mem::replace(&mut found, Err(Trouble::Unknown)));
            found = find();
            before = None;
            if !say(pipe, &introduce(&found)) {
                return;
            }
            continue;
        }
        let Ok((bus, sticks)) = &found else { return };
        let total: usize = sticks.iter().map(|s| s.leds).sum();
        if got as usize != total * 3 {
            return;
        }
        let colors: Vec<[u8; 3]> = bytes[..total * 3].chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        if whole.elapsed() > WHOLE {
            whole = Instant::now();
            before = None;
            // Se não der agora, o quadro abaixo também falha, e o motor fica sabendo por ele.
            let _ = sticks.iter().try_for_each(|s| s.keep(bus));
        }
        let mut at = 0;
        let mut now = colors.clone();
        let painted = sticks.iter().all(|s| {
            let part = at..at + s.leds;
            at = part.end;
            s.paint(bus, &colors[part.clone()], before.as_ref().map(|b| &b[part.clone()]), &mut now[part]).is_ok()
        });
        // Falhou no meio: não se sabe o que chegou, então o próximo quadro vai inteiro.
        before = painted.then_some(now);
        if !say(pipe, &[if painted { PAINTED } else { 0 }]) {
            return;
        }
    }
}
