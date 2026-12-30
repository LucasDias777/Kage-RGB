//! As ventoinhas, numa thread própria: a interface da Gigabyte é lenta e não pode segurar as luzes da memória.

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

use rgb_hw::fan::{self, Fan, Gigabyte, Reading, insist};

/// Quando a placa-mãe não respondeu, tenta de novo neste intervalo.
const RETRY: Duration = Duration::from_secs(10);

#[derive(Default)]
struct Desk {
    boost: u8,
    /// Um motor acabou de chegar: o PC pode ter voltado de uma suspensão.
    fresh: bool,
    /// Alguém quer uma medida nova.
    asked: bool,
    seen: Option<Reading>,
}

#[derive(Clone, Default)]
pub struct Cool(Arc<(Mutex<Desk>, Condvar)>);

fn note() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.with_file_name("ventoinhas.txt"))
}

fn patient<T>(mut work: impl FnMut() -> Option<T>) -> T {
    loop {
        if let Some(done) = work() {
            return done;
        }
        std::thread::sleep(RETRY);
    }
}

impl Cool {
    pub fn start() -> Cool {
        let cool = Cool::default();
        let mine = cool.clone();
        std::thread::spawn(move || mine.run());
        cool
    }

    fn lock(&self) -> MutexGuard<'_, Desk> {
        self.0.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn change(&self, change: impl FnOnce(&mut Desk)) {
        change(&mut self.lock());
        self.0.1.notify_one();
    }

    pub fn arrived(&self) {
        self.change(|d| d.fresh = true);
    }

    /// Sem motor, ninguém pediu nada: volta ao normal.
    pub fn left(&self) {
        self.change(|d| d.boost = 0);
    }

    /// Guarda o pedido e responde com a última medida, sem esperar a próxima.
    pub fn ask(&self, boost: u8) -> Option<(u16, u8)> {
        self.change(|d| (d.boost, d.asked) = (boost.min(100), true));
        self.lock().seen.map(|r| (r.rpm, r.heat))
    }

    fn run(&self) {
        let Some(note) = note() else { return };
        if !fan::known() {
            return;
        }
        // Com o PC ainda ligando, o Windows pode não ter esta interface pronta.
        let gigabyte = patient(Gigabyte::open);
        let mut fan = patient(|| insist(&gigabyte, || Fan::new(&gigabyte, note.clone())));
        let mut done = None;
        loop {
            let mut desk = self.lock();
            while !desk.fresh && !desk.asked && done == Some(desk.boost) {
                desk = self.0.1.wait(desk).unwrap_or_else(|e| e.into_inner());
            }
            let (boost, fresh) = (desk.boost, std::mem::take(&mut desk.fresh));
            desk.asked = false;
            drop(desk);
            if fresh {
                done = insist(&gigabyte, || fan.settle()).and(None);
            }
            if done != Some(boost) {
                done = insist(&gigabyte, || fan.speed_up(boost)).map(|()| boost);
            }
            let seen = insist(&gigabyte, || fan.measure());
            let mut desk = self.lock();
            desk.seen = seen;
            if done.is_none() {
                drop(self.0.1.wait_timeout(desk, RETRY));
            }
        }
    }
}

/// Ao tirar o ajudante do PC: devolve o normal, se ele saiu no meio, e apaga a anotação.
pub fn restore() {
    let Some(note) = note().filter(|n| n.exists()) else { return };
    if let Some(gigabyte) = Gigabyte::open() {
        insist(&gigabyte, || Fan::new(&gigabyte, note.clone())?.speed_up(0));
    }
    let _ = std::fs::remove_file(note);
}
