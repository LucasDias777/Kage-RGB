//! A velocidade das ventoinhas do conector SYS_FAN1, pela interface que a Gigabyte deixa no Windows (`GSA1_ACPIMethod`). Não
//! instala driver nenhum, e só responde a um programa com administrador.
//!
//! Quem manda na velocidade continua sendo a placa-mãe, que acelera pela temperatura. Daqui só sai uma mudança: onde a curva
//! dela começa, e sempre do normal para cima. Se este programa parar no meio, as ventoinhas ficam rápidas, nunca lentas. Os
//! conectores do processador, em que está a bomba do watercooler, não têm como ser alcançados por este módulo.

use std::path::PathBuf;
use std::ptr;
use std::time::Duration;

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::{IWbemClassObject, IWbemLocator, IWbemServices, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_FLAG_RETURN_WBEM_COMPLETE, WbemLocator};
use windows::core::{BSTR, PCWSTR, w};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows_sys::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};

/// As placas em que isto foi lido e provado. Em outra, os mesmos números podem ser de outra coisa.
const BOARDS: [&str; 1] = ["B550M AORUS ELITE"];
/// Onde se escolhe o registro do chip e onde se lê ou grava o valor dele. A escolha só se grava: nesta placa, lê-la de volta a
/// apaga, e tudo passa a responder o registro 0.
const PICK: u16 = 0x0A45;
const VALUE: u16 = 0x0A46;
/// O registro em que o chip diz quem o fez, e a resposta da ITE.
const MAKER: u8 = 0x58;
const ITE: u8 = 0x90;
/// O modo da saída: com o bit 7 ligado, a placa-mãe regula sozinha.
const MODE: u8 = 0x16;
const AUTOMATIC: u8 = 0x80;
/// Onde a curva começa, de 0 a 255. É o único registro que este programa grava.
const START: u8 = 0x6B;
/// As duas metades da contagem de giro.
const TURNS: [u8; 2] = [0x0E, 0x19];
/// A temperatura do processador, em graus.
const HEAT: u8 = 0x2B;

/// Quem lê e grava as portas do chip.
pub trait Ports {
    fn input(&self, port: u16) -> Option<u8>;
    fn output(&self, port: u16, value: u8) -> Option<()>;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Reading {
    pub rpm: u16,
    pub heat: u8,
}

/// O normal da placa-mãe, guardado em disco: se o programa cair com as ventoinhas aceleradas, o próximo sabe para onde voltar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Note {
    normal: u8,
    /// O último valor que este programa mandou.
    last: u8,
}

impl Note {
    fn parse(text: &str) -> Option<Note> {
        let mut parts = text.split_whitespace().map(|p| p.parse().ok());
        Some(Note { normal: parts.next()??, last: parts.next()?? })
    }

    /// Com o que está no chip agora, qual é o normal. Se for o que este programa deixou acelerado, vale o guardado; se não, a
    /// placa-mãe começou de novo, e o normal é o que ela pôs.
    fn normal(old: Option<Note>, now: u8) -> u8 {
        old.filter(|n| n.last == now && n.last > n.normal).map_or(now, |n| n.normal)
    }
}

pub struct Fan<P: Ports> {
    ports: P,
    normal: u8,
    note: PathBuf,
}

impl<P: Ports> Fan<P> {
    /// `note` é o arquivo em que o normal fica guardado.
    pub fn new(ports: P, note: PathBuf) -> Option<Fan<P>> {
        let mut fan = Fan { ports, normal: 0, note };
        if fan.read(MAKER)? != ITE || fan.read(MODE)? & AUTOMATIC == 0 {
            return None;
        }
        fan.settle()?;
        Some(fan)
    }

    /// Vê de novo qual é o normal: depois de uma suspensão, a placa-mãe começa do zero.
    pub fn settle(&mut self) -> Option<()> {
        let old = std::fs::read_to_string(&self.note).ok().and_then(|t| Note::parse(&t));
        self.normal = Note::normal(old, self.read(START)?);
        Some(())
    }

    /// Deixa o registro escolhido.
    fn read(&self, register: u8) -> Option<u8> {
        self.ports.output(PICK, register)?;
        self.ports.input(VALUE)
    }

    /// `boost` vai de 0, o normal da placa-mãe, a 100, tudo. Menos que o normal não existe.
    pub fn speed_up(&self, boost: u8) -> Option<()> {
        // Alguém pôs a saída no manual: a placa-mãe não está cuidando, e não é hora de mexer.
        if self.read(MODE)? & AUTOMATIC == 0 {
            return None;
        }
        let start = self.start(boost);
        let now = self.read(START)?;
        if now == start {
            return Some(());
        }
        // Primeiro o papel, depois o chip: se cair no meio, o que está no chip não é o que está no papel, e vale o do chip.
        std::fs::write(&self.note, format!("{} {start}", self.normal)).ok()?;
        // Gravar no registro errado é o único jeito de estragar algo aqui: se outro programa escolheu outro no meio, a resposta
        // já não é a de um instante atrás.
        if self.read(START)? != now {
            return None;
        }
        self.ports.output(VALUE, start)?;
        (self.read(START)? == start).then_some(())
    }

    fn start(&self, boost: u8) -> u8 {
        let room = u16::from(u8::MAX - self.normal);
        self.normal + (room * u16::from(boost.min(100)) / 100) as u8
    }

    pub fn measure(&self) -> Option<Reading> {
        let count = u32::from(self.read(TURNS[0])?) | u32::from(self.read(TURNS[1])?) << 8;
        let rpm = if (0x40..0xFFFF).contains(&count) { (675_000 / count) as u16 } else { 0 };
        Some(Reading { rpm, heat: self.read(HEAT)? })
    }
}

/// O nome da placa-mãe, como o Windows guarda.
fn board() -> Option<String> {
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (mut text, mut size) = ([0u16; 128], 256u32);
    let got = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, wide(r"HARDWARE\DESCRIPTION\System\BIOS").as_ptr(), wide("BaseBoardProduct").as_ptr(), RRF_RT_REG_SZ, ptr::null_mut(), text.as_mut_ptr().cast(), &mut size)
    };
    let len = text.iter().position(|c| *c == 0)?;
    (got == 0).then(|| String::from_utf16_lossy(&text[..len]).trim().to_owned())
}

/// Esta placa-mãe é uma das que se conhece.
pub fn known() -> bool {
    board().is_some_and(|b| BOARDS.contains(&b.as_str()))
}

/// As portas pela interface da Gigabyte. Vale só na thread que a abriu.
pub struct Gigabyte {
    services: IWbemServices,
    path: BSTR,
    input: IWbemClassObject,
    output: IWbemClassObject,
    /// A mesma trava que os outros programas de placa-mãe usam neste chip.
    turn: HANDLE,
}

impl Drop for Gigabyte {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.turn) };
    }
}

impl Gigabyte {
    pub fn open() -> Option<Gigabyte> {
        known().then(|| Gigabyte::connect().ok().flatten()).flatten()
    }

    fn connect() -> windows::core::Result<Option<Gigabyte>> {
        unsafe {
            // Já estar aberto não é problema.
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
            let none = BSTR::new();
            let services = locator.ConnectServer(&BSTR::from(r"ROOT\WMI"), &none, &none, &none, 0, &none, None)?;
            CoSetProxyBlanket(&services, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, PCWSTR::null(), RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE)?;
            let mut class = None;
            services.GetObject(&BSTR::from("GSA1_ACPIMethod"), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, Some(&mut class), None)?;
            let Some(class) = class else { return Ok(None) };
            let ask = |method: PCWSTR| {
                let (mut takes, mut gives) = (None::<IWbemClassObject>, None);
                class.GetMethod(method, 0, &mut takes, &mut gives)?;
                takes.map(|t| t.SpawnInstance(0)).transpose()
            };
            let (Some(input), Some(output)) = (ask(w!("PIORead8"))?, ask(w!("PIOWrite8"))?) else { return Ok(None) };
            let found = services.ExecQuery(&BSTR::from("WQL"), &BSTR::from("SELECT * FROM GSA1_ACPIMethod"), WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None)?;
            CoSetProxyBlanket(&found, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, PCWSTR::null(), RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE)?;
            let (mut one, mut count) = ([None::<IWbemClassObject>], 0);
            found.Next(5_000, &mut one, &mut count).ok()?;
            let Some(one) = one[0].take() else { return Ok(None) };
            let mut path = VARIANT::default();
            one.Get(w!("__PATH"), 0, &mut path, None, None)?;
            let name: Vec<u16> = r"Global\Access_ISABUS.HTP.Method".encode_utf16().chain([0]).collect();
            let turn = CreateMutexW(ptr::null(), 0, name.as_ptr());
            if turn.is_null() {
                return Ok(None);
            }
            Ok(Some(Gigabyte { services, path: BSTR::try_from(&path)?, input, output, turn }))
        }
    }

    /// Faz `work` com a vez garantida entre os programas. Escolher o registro e usá-lo têm que ir juntos.
    pub fn hold<T>(&self, work: impl FnOnce() -> Option<T>) -> Option<T> {
        let got = unsafe { WaitForSingleObject(self.turn, 500) };
        if got != WAIT_OBJECT_0 && got != WAIT_ABANDONED {
            return None;
        }
        let result = work();
        unsafe { ReleaseMutex(self.turn) };
        result
    }

    fn call(&self, method: &str, with: &IWbemClassObject) -> windows::core::Result<Option<IWbemClassObject>> {
        let mut answer = None;
        unsafe { self.services.ExecMethod(&self.path, &BSTR::from(method), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, with, Some(&mut answer), None)? };
        Ok(answer)
    }
}

impl Ports for &Gigabyte {
    fn input(&self, port: u16) -> Option<u8> {
        unsafe {
            self.input.Put(w!("port"), 0, &VARIANT::from(i32::from(port)), 0).ok()?;
            let answer = self.call("PIORead8", &self.input).ok()??;
            let mut value = VARIANT::default();
            answer.Get(w!("data"), 0, &mut value, None, None).ok()?;
            i32::try_from(&value).ok()?.try_into().ok()
        }
    }

    fn output(&self, port: u16, value: u8) -> Option<()> {
        unsafe {
            self.output.Put(w!("port"), 0, &VARIANT::from(i32::from(port)), 0).ok()?;
            self.output.Put(w!("data"), 0, &VARIANT::from(i32::from(value)), 0).ok()?;
        }
        self.call("PIOWrite8", &self.output).ok().map(drop)
    }
}

/// Tenta algumas vezes: outro programa pode estar com o chip bem nessa hora.
pub fn insist<T>(gigabyte: &Gigabyte, mut work: impl FnMut() -> Option<T>) -> Option<T> {
    (0..5).find_map(|i| {
        if i > 0 {
            std::thread::sleep(Duration::from_millis(100));
        }
        gigabyte.hold(&mut work)
    })
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;

    /// Um chip de mentira, que anota tudo o que gravam nele.
    struct Chip {
        picked: Cell<u8>,
        registers: RefCell<[u8; 256]>,
        written: RefCell<Vec<(u8, u8)>>,
        /// Em quantas leituras outro programa troca o registro escolhido; 0, nunca.
        meddled: Cell<u8>,
    }

    impl Ports for &Chip {
        fn input(&self, port: u16) -> Option<u8> {
            match port {
                // Como na placa de verdade.
                PICK => {
                    self.picked.set(0);
                    Some(0)
                }
                VALUE => {
                    let left = self.meddled.get();
                    self.meddled.set(left.saturating_sub(1));
                    if left == 1 {
                        self.picked.set(0x13);
                    }
                    Some(self.registers.borrow()[usize::from(self.picked.get())])
                }
                _ => panic!("porta {port:#x} não é do chip"),
            }
        }

        fn output(&self, port: u16, value: u8) -> Option<()> {
            match port {
                PICK => self.picked.set(value),
                VALUE => {
                    self.written.borrow_mut().push((self.picked.get(), value));
                    self.registers.borrow_mut()[usize::from(self.picked.get())] = value;
                }
                _ => panic!("porta {port:#x} não é do chip"),
            }
            Some(())
        }
    }

    fn chip(start: u8) -> Chip {
        let mut registers = [0; 256];
        // Os números lidos na placa de verdade, a 902 rpm e 58 graus.
        for (at, value) in [(MAKER, ITE), (MODE, 0xC0), (START, start), (TURNS[0], 0xEC), (TURNS[1], 0x02), (HEAT, 58), (0, 0x19), (0x13, 0xF7)] {
            registers[usize::from(at)] = value;
        }
        Chip { picked: Cell::new(0), registers: RefCell::new(registers), written: RefCell::default(), meddled: Cell::new(0) }
    }

    fn note(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("kage-rgb-{name}-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn so_sobe_e_so_mexe_no_comeco_da_curva() {
        let (chip, note) = (chip(70), note("sobe"));
        let fan = Fan::new(&chip, note.clone()).unwrap();
        assert!(chip.written.borrow().is_empty(), "abrir não muda nada");
        for boost in (0..=255).chain([0]) {
            fan.speed_up(boost).unwrap();
            assert!(chip.registers.borrow()[usize::from(START)] >= 70);
        }
        assert!(chip.written.borrow().iter().all(|(r, v)| *r == START && *v >= 70));
        assert_eq!(chip.registers.borrow()[usize::from(START)], 70);
        fan.speed_up(100).unwrap();
        assert_eq!(chip.registers.borrow()[usize::from(START)], 255);
        let _ = std::fs::remove_file(note);
    }

    #[test]
    fn mede_o_giro_e_a_temperatura() {
        let chip = chip(70);
        let fan = Fan::new(&chip, note("mede")).unwrap();
        assert_eq!(fan.measure(), Some(Reading { rpm: 902, heat: 58 }));
        chip.registers.borrow_mut()[usize::from(TURNS[1])] = 0xFF;
        chip.registers.borrow_mut()[usize::from(TURNS[0])] = 0xFF;
        assert_eq!(fan.measure().unwrap().rpm, 0);
    }

    #[test]
    fn depois_de_cair_acelerado_volta_para_o_normal_de_antes() {
        let (chip, note) = (chip(70), note("cai"));
        Fan::new(&chip, note.clone()).unwrap().speed_up(60).unwrap();
        // Outro programa, com o chip como ficou.
        let fan = Fan::new(&chip, note.clone()).unwrap();
        assert_eq!(fan.normal, 70);
        fan.speed_up(0).unwrap();
        assert_eq!(chip.registers.borrow()[usize::from(START)], 70);
        // A BIOS mudou o normal dela: é o que vale, para cima ou para baixo.
        for new in [100, 50] {
            chip.registers.borrow_mut()[usize::from(START)] = new;
            assert_eq!(Fan::new(&chip, note.clone()).unwrap().normal, new);
        }
        let _ = std::fs::remove_file(note);
    }

    #[test]
    fn chip_estranho_modo_manual_ou_registro_trocado_nao_se_toca() {
        for (at, value) in [(MAKER, 0x12), (MODE, 0x40)] {
            let chip = chip(70);
            chip.registers.borrow_mut()[usize::from(at)] = value;
            assert!(Fan::new(&chip, note("estranho")).is_none());
            assert!(chip.written.borrow().is_empty());
        }
        let (chip, note) = (chip(70), note("trocado"));
        let fan = Fan::new(&chip, note.clone()).unwrap();
        // No começo da curva e na confirmação dele, as leituras que decidem o que gravar.
        for at in 2..=3 {
            chip.meddled.set(at);
            assert_eq!(fan.speed_up(50), None);
            assert_eq!(chip.meddled.get(), 0);
            assert!(chip.written.borrow().is_empty());
        }
        chip.registers.borrow_mut()[usize::from(MODE)] = 0x40;
        assert_eq!(fan.speed_up(50), None);
        assert!(chip.written.borrow().is_empty());
        let _ = std::fs::remove_file(note);
    }

    #[test]
    fn anotacao_estragada_nao_vale() {
        assert_eq!(Note::parse("70 181"), Some(Note { normal: 70, last: 181 }));
        for bad in ["", "70", "x 9", "300 20"] {
            assert_eq!(Note::parse(bad), None);
        }
        assert_eq!(Note::normal(Some(Note { normal: 70, last: 60 }), 60), 60);
    }
}
