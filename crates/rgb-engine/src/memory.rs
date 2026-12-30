//! O lado do motor na conversa com o ajudante, que pinta a memória RAM e regula a velocidade das ventoinhas. Fica numa thread
//! própria: os pentes são lentos (uns 30 quadros por segundo) e não podem segurar as outras luzes.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use std::ptr;

use rgb_core::memory::{AGAIN, FANS, FANS_ANSWER, FOLDER, HELLO, Hello, PAINTED, PIPE, PROGRAM, TASK, Trouble, VERSION, WITH_FANS, read_fans_answer, read_hello};
use rgb_core::state::Fan;
use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING, ReadFile, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT, WriteFile};
use windows_sys::Win32::System::Pipes::{PIPE_READMODE_MESSAGE, SetNamedPipeHandleState};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use crate::lights::Order;
use crate::wide;

/// Quadros da memória por segundo, no máximo: ela não mostra mais que isto, e cada quadro custa processador.
const FRAME: Duration = Duration::from_millis(40);
/// Quantas vezes procurar os pentes de novo quando o ajudante responde e não acha nenhum: ligando o PC, eles podem demorar. Já com
/// o canal ocupado, ou com o ajudante caído, ele tenta sempre.
const TRIES: u32 = 5;

/// Quanto esperar para a próxima tentativa: 10 segundos, 20, 40, até 5 minutos.
fn pause(tries: u32) -> Duration {
    Duration::from_secs((10 << tries.min(5)).min(300))
}

#[derive(Default)]
struct Inbox {
    /// Só o quadro mais novo interessa.
    frame: Option<Vec<u8>>,
    /// Um quadro está indo para os pentes agora.
    busy: bool,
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

    /// Espera o quadro que está na fila chegar aos pentes, até este limite.
    pub fn flush(&self, limit: Instant) {
        while Instant::now() < limit && { let i = self.shared.lock(); i.busy || i.frame.is_some() } {
            std::thread::sleep(Duration::from_millis(5));
        }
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

    fn hello(&self) -> Option<Hello> {
        let mut bytes = [0u8; HELLO + 1];
        let got = self.hear(&mut bytes)?;
        read_hello(&bytes[..got])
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
fn connect() -> Option<Link> {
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
    let hello = helper.hello()?;
    Some(Link { helper, hello })
}

/// Um ajudante do outro lado, e o que ele contou.
struct Link {
    helper: Helper,
    hello: Hello,
}

impl Link {
    /// Os bytes de um quadro.
    fn size(&self) -> usize {
        self.hello.sticks.iter().map(|l| usize::from(*l) * 3).sum()
    }
}

fn run(shared: &Shared, orders: &Sender<Order>) {
    let mut link: Option<Link> = None;
    // Quadros seguidos que não chegaram, e as tentativas de achar o ajudante ou os pentes.
    let (mut failed, mut tries) = (0, 0);
    let mut retry: Option<Instant> = None;
    loop {
        let mut inbox = shared.lock();
        let late = |retry: Option<Instant>| retry.is_some_and(|at| at <= Instant::now());
        while !inbox.connect && !inbox.quit && !inbox.fans && inbox.frame.is_none() && !late(retry) {
            inbox = match retry {
                Some(at) => shared.0.1.wait_timeout(inbox, at.saturating_duration_since(Instant::now())).unwrap_or_else(|e| e.into_inner()).0,
                None => shared.0.1.wait(inbox).unwrap_or_else(|e| e.into_inner()),
            };
        }
        let (asked, quit, frame) = (std::mem::take(&mut inbox.connect), inbox.quit, inbox.frame.take());
        let fans = std::mem::take(&mut inbox.fans).then_some(inbox.boost);
        inbox.busy = frame.is_some();
        drop(inbox);
        if !quit && (asked || late(retry)) {
            tries = if asked { 0 } else { tries + 1 };
            let old = link.as_ref().map(|l| l.hello.clone());
            // Com o ajudante ali, basta pedir para procurar os pentes: trocá-lo por outro faria as ventoinhas perderem o ritmo.
            let looked = match &mut link {
                Some(link) if !asked => link.helper.say(&AGAIN).and_then(|()| link.helper.hello()).map(|hello| link.hello = hello).is_some(),
                _ => false,
            };
            if !looked {
                // Ele atende um de cada vez: o antigo sai antes.
                drop(link.take());
                link = connect();
            }
            retry = match &link {
                Some(link) if !link.hello.sticks.is_empty() || link.hello.version < VERSION => None,
                Some(link) if tries >= TRIES && link.hello.trouble != Trouble::Busy => None,
                None if !installed() => None,
                _ => Some(Instant::now() + pause(tries)),
            };
            failed = 0;
            let new = link.as_ref().map(|l| l.hello.clone());
            // Um ajudante que acabou de chegar ainda não sabe o quanto acelerar.
            shared.change(|i| (i.fans, i.busy) = (i.fans | !looked, false));
            if asked || new != old {
                let _ = orders.send(Order::Helper(new));
            }
            continue;
        }
        let mut lost = false;
        if let (Some(link), Some(boost)) = (&link, fans)
            && link.hello.version >= WITH_FANS
        {
            match link.helper.fans(boost) {
                Some(seen) => drop(orders.send(Order::Fan(seen))),
                None => lost = true,
            }
        }
        if let (Some(link), Some(frame), false) = (&link, frame, lost) {
            let began = Instant::now();
            if frame.len() == link.size() {
                match link.helper.paint(&frame) {
                    Some(true) => failed = 0,
                    // Outro programa segurou o canal: o próximo quadro tenta de novo. Muitas vezes seguidas, recomeça do zero.
                    Some(false) if failed < 40 => failed += 1,
                    _ => lost = true,
                }
            }
            shared.lock().busy = false;
            if !quit {
                std::thread::sleep(FRAME.saturating_sub(began.elapsed()));
            }
        }
        shared.lock().busy = false;
        if quit {
            return;
        }
        if lost {
            link = None;
            tries = 0;
            retry = Some(Instant::now() + pause(0));
            let _ = orders.send(Order::Helper(None));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_espera_cresce_e_para_em_cinco_minutos() {
        assert_eq!((0..8).map(|n| pause(n).as_secs()).collect::<Vec<_>>(), [10, 20, 40, 80, 160, 300, 300, 300]);
    }
}
