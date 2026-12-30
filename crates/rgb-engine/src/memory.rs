//! O lado do motor na conversa com o ajudante, que pinta a memória RAM e regula a velocidade das ventoinhas. Fica numa thread
//! própria: os pentes são lentos (uns 30 quadros por segundo) e não podem segurar as outras luzes.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;
use std::ptr;

use rgb_core::memory::{FANS, FANS_ANSWER, FOLDER, HELLO, PAINTED, PIPE, PROGRAM, TASK, VERSION, read_fans_answer, read_hello};
use rgb_core::state::Fan;
use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING, ReadFile, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT, WriteFile};
use windows_sys::Win32::System::Pipes::{PIPE_READMODE_MESSAGE, SetNamedPipeHandleState};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::lights::Order;
use crate::wide;

/// Quadros da memória por segundo, no máximo: ela não mostra mais que isto, e cada quadro custa processador.
const FRAME: Duration = Duration::from_millis(40);

#[derive(Default)]
struct Inbox {
    /// Só o quadro mais novo interessa.
    frame: Option<Vec<u8>>,
    /// O quanto acelerar as ventoinhas, e se é hora de dizer isso ao ajudante e ouvir a medida.
    boost: u8,
    fans: bool,
    connect: bool,
    quit: bool,
}

#[derive(Clone, Default)]
struct Shared(Arc<(Mutex<Inbox>, Condvar)>);

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inbox> {
        self.0.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn change(&self, change: impl FnOnce(&mut Inbox)) {
        change(&mut self.lock());
        self.0.1.notify_one();
    }
}

pub struct Memory {
    shared: Shared,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Memory {
    /// Os pentes encontrados, ou a falta deles, chegam às luzes por `orders`.
    pub fn start(orders: Sender<Order>) -> Memory {
        let shared = Shared::default();
        shared.change(|i| i.connect = true);
        let mine = shared.clone();
        Memory { shared, thread: Some(std::thread::spawn(move || run(&mine, &orders))) }
    }

    pub fn paint(&self, colors: Vec<u8>) {
        self.shared.change(|i| i.frame = Some(colors));
    }

    /// O quanto acelerar as ventoinhas além do normal.
    pub fn speed_up(&self, boost: u8) {
        self.shared.change(|i| {
            i.fans |= i.boost != boost;
            i.boost = boost;
        });
    }

    /// Pede uma medida nova das ventoinhas.
    pub fn look(&self) {
        self.shared.change(|i| i.fans = true);
    }

    pub fn reconnect(&self) {
        self.shared.change(|i| i.connect = true);
    }

    /// Espera o último quadro sair e solta o ajudante.
    pub fn quit(&mut self) {
        self.shared.change(|i| i.quit = true);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Helper(HANDLE);

impl Drop for Helper {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

impl Helper {
    fn reach() -> Option<Helper> {
        unsafe {
            let pipe = CreateFileW(wide(PIPE).as_ptr(), GENERIC_READ | GENERIC_WRITE, 0, ptr::null(), OPEN_EXISTING, SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION, ptr::null_mut());
            if pipe == INVALID_HANDLE_VALUE {
                return None;
            }
            let helper = Helper(pipe);
            let mode = PIPE_READMODE_MESSAGE;
            (SetNamedPipeHandleState(pipe, &mode, ptr::null(), ptr::null()) != 0).then_some(helper)
        }
    }

    fn hear(&self, into: &mut [u8]) -> Option<usize> {
        let mut got = 0;
        let read = unsafe { ReadFile(self.0, into.as_mut_ptr(), into.len() as u32, &mut got, ptr::null_mut()) };
        (read != 0).then_some(got as usize)
    }

    fn say(&self, bytes: &[u8]) -> Option<()> {
        let mut sent = 0;
        (unsafe { WriteFile(self.0, bytes.as_ptr(), bytes.len() as u32, &mut sent, ptr::null_mut()) } != 0).then_some(())
    }

    fn paint(&self, colors: &[u8]) -> Option<bool> {
        self.say(colors)?;
        let mut answer = [0u8; 4];
        self.hear(&mut answer).map(|n| n == 1 && answer[0] == PAINTED)
    }

    /// Manda o quanto acelerar e ouve a última medida.
    fn fans(&self, boost: u8) -> Option<Option<Fan>> {
        self.say(&[FANS, boost])?;
        let mut answer = [0u8; FANS_ANSWER];
        let got = self.hear(&mut answer)?;
        read_fans_answer(&answer[..got]).map(|seen| seen.map(|(rpm, heat)| Fan { rpm, heat }))
    }
}

fn installed() -> bool {
    std::env::var_os("ProgramFiles").is_some_and(|p| PathBuf::from(p).join(FOLDER).join(PROGRAM).exists())
}

/// Fala com o ajudante que já está aberto, ou pede ao Windows para abri-lo.
fn connect() -> Option<(Helper, (u8, Vec<u8>))> {
    if !installed() {
        return None;
    }
    let helper = Helper::reach().or_else(|| {
        let system = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from).join(r"System32\schtasks.exe");
        let _ = Command::new(system).args(["/run", "/tn", TASK]).creation_flags(CREATE_NO_WINDOW).status();
        (0..50).find_map(|_| {
            std::thread::sleep(Duration::from_millis(100));
            Helper::reach()
        })
    })?;
    let mut bytes = [0u8; HELLO + 1];
    let got = helper.hear(&mut bytes)?;
    Some((helper, read_hello(&bytes[..got])?))
}

fn run(shared: &Shared, orders: &Sender<Order>) {
    // O ajudante, os bytes de um quadro e se ele conhece as ventoinhas.
    let mut link: Option<(Helper, usize, bool)> = None;
    let mut failed = 0;
    loop {
        let mut inbox = shared.lock();
        while !inbox.connect && !inbox.quit && !inbox.fans && inbox.frame.is_none() {
            inbox = shared.0.1.wait(inbox).unwrap_or_else(|e| e.into_inner());
        }
        let (again, quit, frame) = (std::mem::take(&mut inbox.connect), inbox.quit, inbox.frame.take());
        // Um ajudante novo ainda não sabe o quanto acelerar.
        let fans = (std::mem::take(&mut inbox.fans) || again).then_some(inbox.boost);
        inbox.fans |= again;
        drop(inbox);
        if again && !quit {
            // O ajudante atende um de cada vez: o antigo sai antes.
            drop(link.take());
            let found = connect();
            let sticks = found.as_ref().map(|(_, (_, s))| s.clone());
            let outdated = found.as_ref().is_some_and(|(_, (version, _))| *version < VERSION);
            link = found.map(|(helper, (_, sticks))| (helper, sticks.iter().map(|l| usize::from(*l) * 3).sum(), !outdated));
            failed = 0;
            let _ = orders.send(Order::Helper { sticks, outdated });
            continue;
        }
        if let (Some((helper, _, true)), Some(boost)) = (&link, fans) {
            match helper.fans(boost) {
                Some(seen) => drop(orders.send(Order::Fan(seen))),
                None => {
                    link = None;
                    let _ = orders.send(Order::Helper { sticks: None, outdated: false });
                }
            }
        }
        if let (Some((helper, size, _)), Some(frame)) = (&link, frame) {
            let began = std::time::Instant::now();
            if frame.len() == *size {
                match helper.paint(&frame) {
                    Some(true) => failed = 0,
                    // Outro programa segurou o canal: o próximo quadro tenta de novo. Muitas vezes seguidas, recomeça do zero.
                    Some(false) if failed < 40 => failed += 1,
                    _ => {
                        link = None;
                        let _ = orders.send(Order::Helper { sticks: None, outdated: false });
                    }
                }
            }
            if !quit {
                std::thread::sleep(FRAME.saturating_sub(began.elapsed()));
            }
        }
        if quit {
            return;
        }
    }
}
