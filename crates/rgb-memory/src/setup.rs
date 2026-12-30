//! Pôr e tirar o ajudante. Ele mora na pasta de programas do Windows, onde só um administrador escreve: se ficasse numa pasta do
//! usuário, qualquer programa poderia trocá-lo por outro e ganhar administrador pela tarefa.

use std::io;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use std::ptr;

use rgb_core::memory::{FOLDER, PROGRAM, TASK};
use rgb_core::state::{ENGINE_CLASS, MSG_MEMORY};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LocalFree};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::UI::Shell::{FOLDERID_ProgramFiles, SHGetKnownFolderPath};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

use crate::wide;

unsafe fn text(from: *const u16) -> String {
    let len = (0..).take_while(|i| unsafe { *from.add(*i) } != 0).count();
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(from, len) })
}

/// Perguntada ao Windows, e não a uma variável de ambiente, que outro programa poderia mudar.
fn home() -> io::Result<PathBuf> {
    unsafe {
        let mut path = ptr::null_mut();
        if SHGetKnownFolderPath(&FOLDERID_ProgramFiles, 0, ptr::null_mut(), &mut path) < 0 {
            return Err(io::Error::last_os_error());
        }
        let folder = PathBuf::from(text(path)).join(FOLDER);
        CoTaskMemFree(path.cast());
        Ok(folder)
    }
}

/// A pasta System32, também perguntada ao Windows.
pub fn system() -> io::Result<PathBuf> {
    let mut path = [0u16; 260];
    match unsafe { GetSystemDirectoryW(path.as_mut_ptr(), 260) } as usize {
        len @ 1..260 => Ok(PathBuf::from(String::from_utf16_lossy(&path[..len]))),
        _ => Err(io::Error::last_os_error()),
    }
}

fn tasks(args: &[&str]) -> io::Result<bool> {
    Ok(Command::new(system()?.join("schtasks.exe")).args(args).creation_flags(CREATE_NO_WINDOW).status()?.success())
}

/// O número de conta (SID) de quem deu o "Sim": a tarefa vale só para essa pessoa.
fn account() -> io::Result<String> {
    unsafe {
        let mut token: HANDLE = ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(io::Error::last_os_error());
        }
        let (mut buffer, mut used) = ([0u64; 32], 0);
        let got = GetTokenInformation(token, TokenUser, buffer.as_mut_ptr().cast(), size_of_val(&buffer) as u32, &mut used);
        CloseHandle(token);
        let mut shown = ptr::null_mut();
        if got == 0 || ConvertSidToStringSidW((*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut shown) == 0 {
            return Err(io::Error::last_os_error());
        }
        let sid = text(shown);
        LocalFree(shown.cast());
        Ok(sid)
    }
}

/// Encerra o ajudante que estiver aberto e espera o arquivo ficar livre.
fn stop(program: &std::path::Path) {
    let _ = tasks(&["/end", "/tn", TASK]);
    for _ in 0..30 {
        if !program.exists() || std::fs::OpenOptions::new().write(true).open(program).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn tell_engine() {
    unsafe {
        let engine = FindWindowW(wide(ENGINE_CLASS).as_ptr(), ptr::null());
        if !engine.is_null() {
            PostMessageW(engine, MSG_MEMORY, 0, 0);
        }
    }
}

pub fn install() -> io::Result<()> {
    let folder = home()?;
    let program = folder.join(PROGRAM);
    stop(&program);
    std::fs::create_dir_all(&folder)?;
    std::fs::copy(std::env::current_exe()?, &program)?;
    let task = format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Author>Kage RGB</Author><Description>Acende as luzes da memória RAM e regula as ventoinhas a pedido do Kage RGB.</Description></RegistrationInfo>
  <Triggers />
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>5</Priority>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author"><Exec><Command>"{program}"</Command></Exec></Actions>
</Task>
"#,
        user = account()?,
        program = program.display()
    );
    let draft = folder.join("tarefa.xml");
    let bytes: Vec<u8> = [0xFEFF].into_iter().chain(task.encode_utf16()).flat_map(u16::to_le_bytes).collect();
    std::fs::write(&draft, bytes)?;
    let made = tasks(&["/create", "/f", "/tn", TASK, "/xml", &draft.to_string_lossy()]);
    std::fs::remove_file(&draft)?;
    if !made? {
        return Err(io::Error::other("a tarefa não foi criada"));
    }
    // Sem o driver, o ajudante ainda serve às ventoinhas: a falha dele não desfaz o que já deu certo.
    let _ = crate::driver::mend(&folder);
    tell_engine();
    Ok(())
}

pub fn remove() -> io::Result<()> {
    let folder = home()?;
    let program = folder.join(PROGRAM);
    stop(&program);
    crate::cool::restore();
    tasks(&["/delete", "/f", "/tn", TASK])?;
    if program.exists() {
        std::fs::remove_file(&program)?;
    }
    crate::driver::forget(&folder);
    // Só sai se estiver vazia.
    let _ = std::fs::remove_dir(&folder);
    tell_engine();
    Ok(())
}
