//! A luz da placa de vídeo, numa thread própria: cada zona leva uns 2 ms, e às vezes o driver segura o pedido por mais de 10.

use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use rgb_hw::pny::Card;

use crate::lights::Order;

/// 12 quadros por segundo: o driver prende um núcleo enquanto fala com a placa, e três zonas não pedem mais que isto.
const FRAME: Duration = Duration::from_millis(80);

#[derive(Default)]
struct Inbox {
    /// Só o quadro mais novo interessa.
    frame: Option<Vec<[u8; 3]>>,
    /// Um quadro está indo para a placa agora.
    busy: bool,
    open: bool,
    quit: bool,
}

pub struct Graphics {
    shared: Arc<(Mutex<Inbox>, Condvar)>,
    thread: Option<std::thread::JoinHandle<()>>,
}

fn lock(shared: &(Mutex<Inbox>, Condvar)) -> MutexGuard<'_, Inbox> {
    shared.0.lock().unwrap_or_else(|e| e.into_inner())
}

impl Graphics {
    /// Quantas zonas a placa tem chega às luzes por `orders`.
    pub fn start(orders: Sender<Order>) -> Graphics {
        let shared = Arc::new((Mutex::new(Inbox { open: true, ..Inbox::default() }), Condvar::new()));
        let mine = shared.clone();
        Graphics { shared, thread: Some(std::thread::spawn(move || run(&mine, &orders))) }
    }

    fn change(&self, change: impl FnOnce(&mut Inbox)) {
        change(&mut lock(&self.shared));
        self.shared.1.notify_one();
    }

    pub fn paint(&self, colors: Vec<[u8; 3]>) {
        self.change(|i| i.frame = Some(colors));
    }

    pub fn reopen(&self) {
        self.change(|i| i.open = true);
    }

    /// Espera o quadro que está na fila chegar à placa, até este limite.
    pub fn flush(&self, limit: Instant) {
        while Instant::now() < limit && { let i = lock(&self.shared); i.busy || i.frame.is_some() } {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Espera o último quadro sair.
    pub fn quit(&mut self) {
        self.change(|i| i.quit = true);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run(shared: &(Mutex<Inbox>, Condvar), orders: &Sender<Order>) {
    let mut card: Option<Card> = None;
    loop {
        let mut inbox = lock(shared);
        while !inbox.open && !inbox.quit && inbox.frame.is_none() {
            inbox = shared.1.wait(inbox).unwrap_or_else(|e| e.into_inner());
        }
        let (open, quit, frame) = (std::mem::take(&mut inbox.open), inbox.quit, inbox.frame.take());
        inbox.busy = frame.is_some();
        drop(inbox);
        if open && !quit {
            // Logo depois de ligar, o canal pode estar ocupado: insiste algumas vezes antes de desistir.
            card = (0..3).find_map(|i| {
                std::thread::sleep(Duration::from_secs(3 * i));
                Card::open()
            });
            let _ = orders.send(Order::Graphics(card.as_ref().map_or(0, |c| c.zones as u8)));
        }
        if let (Some(card), Some(frame)) = (&mut card, frame) {
            let began = Instant::now();
            let painted = card.paint(&frame);
            lock(shared).busy = false;
            if !quit {
                std::thread::sleep(FRAME.saturating_sub(began.elapsed()));
            }
            if !painted {
                // Com tudo parado não vem outro quadro: este mesmo volta para a fila, se nenhum mais novo chegou.
                lock(shared).frame.get_or_insert(frame);
            }
        }
        lock(shared).busy = false;
        if quit {
            return;
        }
    }
}
