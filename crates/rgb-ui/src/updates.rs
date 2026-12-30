//! A atualização na janela: procurar, avisar no cartão, instalar e reabrir; e a tela Novidades. Quem baixa e troca é o `update`.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;

use rgb_core::Config;
use rgb_core::release::{Ask, Known, is_newer};
use slint::{ComponentHandle, ModelRc, SharedString, Timer, VecModel, Weak};

use crate::notes::NOTES;
use crate::single::{self, seconds};
use crate::update::{self, Release};
use crate::{App, AppWindow, ReleaseNote, frame, system, toast};

/// Os momentos da atualização, na numeração da tela.
const IDLE: i32 = 0;
const LOOKING: i32 = 1;
const CURRENT: i32 = 2;
const FOUND: i32 = 3;
const DOWNLOADING: i32 = 4;
const INSTALLING: i32 = 5;
const FAILED: i32 = 6;
/// Acabou de atualizar.
const DONE: i32 = 7;
/// Os passos da instalação. `NOWHERE`: o erro foi ao procurar.
const NOWHERE: i32 = -1;
const DOWNLOAD: i32 = 0;
const VERIFY: i32 = 1;
const TRY: i32 = 2;
const REOPEN: i32 = 3;
/// Os diálogos.
pub const UPDATES: i32 = 1;
const NEWS: i32 = 2;
/// O tamanho da faixa do computador na tela da atualização, em pontos.
const HERO: (f32, f32) = (620.0, 236.0);
/// Espera a janela assentar antes de ir à internet.
const FIRST: Duration = Duration::from_secs(4);
/// Quanto o "Pronto, reabrindo" fica na tela.
const READ: Duration = Duration::from_millis(800);

thread_local! {
    /// A versão achada, esperando o "Instalar agora".
    static LATEST: RefCell<Option<Release>> = const { RefCell::new(None) };
    /// "Instalar agora" da notificação: instala assim que a procura achar.
    static INSTALL: Cell<bool> = const { Cell::new(false) };
}

type Shared = Rc<RefCell<App>>;

fn texts(list: impl IntoIterator<Item = impl Into<SharedString>>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(list.into_iter().map(Into::into).collect::<Vec<SharedString>>()))
}

/// `--procurar`: o motor abre a janela assim de tempos em tempos, para não carregar a internet dentro dele. Não mostra nada além do
/// aviso, e só quando há versão nova.
pub fn look_quietly() {
    let config = Config::load(&Config::path());
    let current = update::current();
    let (true, Ok(Some(release))) = (config.check_updates, update::latest()) else { return };
    let mut known = Known { latest: release.version.clone(), ..Known::load() };
    if !is_newer(&release.version, &current) {
        toast::clear();
    } else if config.may_announce(&release.version, seconds()) && known.may_tell(&release.version, seconds()) {
        // Com a janela à vista, quem avisa é o cartão dela.
        if single::tell_window(Ask::NewVersion) || toast::show(&release.version, &current).is_ok() {
            (known.told, known.told_at) = (release.version, seconds());
        }
    }
    known.save();
}

pub fn wire(ui: &AppWindow, app: &Shared, ask: Ask, came_from_older: bool) {
    ui.set_update_step(NOWHERE);
    ui.set_release_notes(ModelRc::new(VecModel::from(
        NOTES.iter().map(|n| ReleaseNote { version: n.version.into(), date: n.date.into(), title: n.title.into(), items: texts(n.items.iter().copied()) }).collect::<Vec<_>>(),
    )));
    ui.set_check_updates(app.borrow().config.check_updates);
    {
        let (weak, app) = (ui.as_weak(), app.clone());
        ui.on_check_update(move || {
            if let Some(ui) = weak.upgrade() {
                look(&ui, &app, true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_apply_update(move || {
            if let Some(ui) = weak.upgrade() {
                install(&ui);
            }
        });
    }
    {
        let (weak, app) = (ui.as_weak(), app.clone());
        ui.on_update_later(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_update_card(false);
                let mut app = app.borrow_mut();
                app.config.announce_later(&ui.get_update_version(), seconds());
                app.moved = true;
            }
        });
    }
    {
        let app = app.clone();
        ui.on_check_updates_changed(move |on| {
            let mut app = app.borrow_mut();
            (app.config.check_updates, app.moved) = (on, true);
        });
    }
    ui.on_releases_opened(|| frame::open(Path::new(&format!("https://github.com/{}/releases", update::REPO))));

    welcome(ui, app, came_from_older);
    run(ui, app, ask);
    if app.borrow().config.check_updates {
        let (weak, app) = (ui.as_weak(), app.clone());
        Timer::single_shot(FIRST, move || {
            // Um pedido da notificação ou da bandeja pode já ter procurado.
            if let Some(ui) = weak.upgrade().filter(|ui| ui.get_update_state() == IDLE) {
                look(&ui, &app, false);
            }
        });
    }
}

/// Os pedidos que chegam com a janela já aberta. Chamar com ela na tela.
pub fn listen(ui: &AppWindow, app: &Shared) {
    let Some(window) = frame::hwnd(ui.window()) else { return };
    let (weak, app) = (ui.as_weak(), app.clone());
    single::listen(window, move |ask| {
        if let Some(ui) = weak.upgrade() {
            run(&ui, &app, ask);
        }
    });
}

pub fn run(ui: &AppWindow, app: &Shared, ask: Ask) {
    match ask {
        Ask::Show => {}
        Ask::News => ui.set_dialog(NEWS),
        Ask::Updates => {
            ui.set_dialog(UPDATES);
            if ui.get_update_state() != FOUND {
                look(ui, app, true);
            }
        }
        // Já achada por esta janela: o cartão dela já apareceu.
        Ask::NewVersion if ui.get_update_state() == FOUND => {}
        Ask::NewVersion => look(ui, app, false),
        Ask::Install => {
            ui.set_dialog(UPDATES);
            if ui.get_update_state() == FOUND {
                install(ui);
            } else if !busy(ui) {
                INSTALL.set(true);
                look(ui, app, true);
            }
        }
    }
}

fn busy(ui: &AppWindow) -> bool {
    matches!(ui.get_update_state(), DOWNLOADING | INSTALLING)
}

/// Na primeira abertura de uma versão nova, a tela conta uma vez que atualizou. Numa instalação do zero, só anota.
fn welcome(ui: &AppWindow, app: &Shared, came_from_older: bool) {
    let current = update::current();
    let mut app = app.borrow_mut();
    let seen = std::mem::replace(&mut app.config.seen_version, current.clone());
    if seen == current {
        return;
    }
    app.moved = true;
    // Até a 0.8 a versão aberta não ficava anotada.
    if came_from_older && (seen.is_empty() || is_newer(&current, &seen)) {
        let note = NOTES.iter().find(|n| n.version == current);
        ui.set_update_items(texts(note.into_iter().flat_map(|n| n.items.iter().copied())));
        ui.set_update_state(DONE);
        ui.set_dialog(UPDATES);
    }
}

/// Procura a última versão sem segurar a tela. Sozinha (`wanted` falso), avisa num cartão quando há e fica quieta se a internet
/// falhar.
fn look(ui: &AppWindow, app: &Shared, wanted: bool) {
    if busy(ui) || ui.get_update_state() == LOOKING {
        return;
    }
    let before = ui.get_update_state();
    ui.set_update_state(LOOKING);
    ui.set_update_detail("".into());
    let config = app.borrow().config.clone();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let (result, current) = (update::latest(), update::current());
        if let Ok(Some(release)) = &result {
            Known { latest: release.version.clone(), ..Known::load() }.save();
        }
        let _ = weak.upgrade_in_event_loop(move |ui| {
            let install_now = INSTALL.take();
            match result {
                Ok(Some(release)) if is_newer(&release.version, &current) => {
                    let notes = update::plain(&release.notes);
                    ui.set_update_state(FOUND);
                    ui.set_update_version(release.version.as_str().into());
                    ui.set_update_changes(texts(update::highlights(update::items(&notes))));
                    ui.set_update_items(texts(update::items(&notes)));
                    ui.set_update_size(megabytes(update::weight(&release)).into());
                    if !wanted && config.may_announce(&release.version, seconds()) {
                        ui.set_update_card(ui.get_dialog() == 0);
                    }
                    LATEST.set(Some(release));
                    if install_now {
                        install(&ui);
                    }
                }
                Ok(_) => {
                    ui.set_update_state(CURRENT);
                    ui.set_update_detail(format!("É a mais recente. Procurado às {}.", system::clock()).into());
                }
                Err(e) if wanted => {
                    ui.set_update_step(NOWHERE);
                    ui.set_update_state(FAILED);
                    ui.set_update_detail(format!("Não deu para procurar: {e}.").into());
                }
                Err(_) => ui.set_update_state(before),
            }
        });
    });
}

/// Baixa, confere e instala a versão achada; no fim, o motor e a janela reabrem já na nova.
fn install(ui: &AppWindow) {
    let Some(release) = LATEST.with_borrow(Clone::clone) else { return };
    let refuse = |text: &str| {
        ui.set_update_step(DOWNLOAD);
        ui.set_update_state(FAILED);
        ui.set_update_detail(text.into());
    };
    let Some(folder) = update::home() else { return refuse("Não achou a pasta do Kage RGB.") };
    if update::from_source(&folder) {
        return refuse("Esta cópia foi compilada do código (pasta target): atualize pelo código.");
    }
    ui.set_update_step(DOWNLOAD);
    ui.set_update_state(DOWNLOADING);
    ui.set_update_progress(0.0);
    ui.set_update_detail("".into());
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let step = |step: i32| {
            let _ = weak.upgrade_in_event_loop(move |ui| {
                ui.set_update_step(step);
                ui.set_update_state(INSTALLING);
            });
        };
        let done = update::download(&release, &folder, progress(&weak))
            .inspect(|_| step(VERIFY))
            .and_then(|files| update::verify_all(&release, &files).map(|()| files))
            .inspect(|_| step(TRY))
            .and_then(|files| update::install(&folder, &files, update::check));
        match done {
            Ok(()) => {
                step(REOPEN);
                system::restart_engine();
                std::thread::sleep(READ);
                let _ = weak.upgrade_in_event_loop(move |ui| reopen(&ui, &folder));
            }
            Err(e) => {
                let mut letters = e.chars();
                let e: String = letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect();
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    ui.set_update_state(FAILED);
                    ui.set_update_detail(format!("{e}.").into());
                });
            }
        }
    });
}

/// "23 MB", como o Windows mostra.
fn megabytes(bytes: u64) -> String {
    format!("{} MB", bytes.div_ceil(1024 * 1024))
}

/// Repassa à janela no máximo uma vez a cada centésimo do caminho.
fn progress(weak: &Weak<AppWindow>) -> impl Fn(u64, u64) + Clone + Send + 'static {
    let (weak, shown) = (weak.clone(), Arc::new(AtomicI32::new(-1)));
    move |done, total| {
        let part = (done as f32 / total.max(1) as f32).min(1.0);
        let percent = (part * 100.0) as i32;
        if shown.swap(percent, Ordering::Relaxed) != percent {
            let size = format!("{} de {}", done / (1024 * 1024), megabytes(total));
            let _ = weak.upgrade_in_event_loop(move |ui| {
                ui.set_update_progress(part);
                ui.set_update_size(size.into());
            });
        }
    }
}

/// Um quadro da faixa da atualização: o computador apagado, com as luzes da pessoa acendendo conforme a versão chega.
pub fn draw(ui: &AppWindow, app: &mut App, step: f32) {
    let state = ui.get_update_state();
    let time = rgb_core::now().rem_euclid(3_600.0);
    let target = match state {
        DOWNLOADING => ui.get_update_progress(),
        // Procurando, a luz vai e volta.
        LOOKING => 0.5 - 0.5 * (time * 2.2).cos() as f32,
        FAILED => 0.0,
        _ => 1.0,
    };
    app.lit += (target - app.lit) * (1.0 - (-step * 6.0).exp());
    let mut leds = app.lights_up_to(app.lit);
    if state == FAILED {
        // Só uma brasa vermelha: parou, mas o computador continua inteiro.
        let glow = 0.30 + 0.08 * (time * 2.0).sin() as f32;
        leds.iter_mut().flat_map(|(_, l)| l).for_each(|c| *c = [glow, glow * 0.10, glow * 0.06]);
    }
    let scale = ui.window().scale_factor();
    let size = ((HERO.0 * scale).round() as u32, (HERO.1 * scale).round() as u32);
    if let Some(picture) = app.stage.hero(&app.config, &leds, size, time) {
        ui.set_hero(picture);
    }
}

/// Abre a janela da versão nova e fecha esta. A nova espera este processo sair antes de aparecer.
fn reopen(ui: &AppWindow, folder: &Path) {
    match Command::new(folder.join(update::FILES[0])).args([single::AFTER_ARG, &std::process::id().to_string()]).spawn() {
        Ok(next) => {
            single::allow_front(next.id());
            let _ = ui.hide();
        }
        Err(e) => {
            ui.set_update_step(REOPEN);
            ui.set_update_state(FAILED);
            ui.set_update_detail(format!("A versão nova está instalada, mas não reabriu ({e}). Feche o Kage RGB e abra de novo.").into());
        }
    }
}
