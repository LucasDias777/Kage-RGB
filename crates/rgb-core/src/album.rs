//! Presets num arquivo, para guardar ou passar a outra pessoa. Vão junto os efeitos montados que eles usam e a lista das peças de
//! onde saíram, porque o número de cada peça muda de um PC para o outro.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::{Config, Kind, Part, Preset};
use crate::own::Own;
use crate::release::is_newer;

/// "sala.kagergb"
pub const EXTENSION: &str = "kagergb";
const APP: &str = "Kage RGB";
/// Um arquivo de presets tem poucos KB. Maior que isto, é outra coisa.
const LARGEST: u64 = 4 * 1024 * 1024;
/// Quantos presets e quantos efeitos montados cabem, somando os que já existem.
const MOST: usize = 200;
/// O tamanho de um nome.
const NAME: usize = 40;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Album {
    app: String,
    /// A versão do Kage RGB que o gravou.
    version: String,
    parts: Vec<Part>,
    own: Vec<Own>,
    presets: Vec<Preset>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    /// O Windows não deixou ler ou gravar.
    Disk,
    /// Não é um arquivo de presets, ou está estragado.
    Strange,
    /// Usa algo que só uma versão mais nova conhece.
    Newer,
}

/// Um nome livre: o próprio, ou ele com um número.
fn free(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let name: String = name.trim().chars().take(NAME).collect();
    let name = if name.is_empty() { "Preset".to_string() } else { name };
    if !taken(&name) {
        return name;
    }
    (2..).map(|n| format!("{name} {n}")).find(|n| !taken(n)).unwrap_or(name)
}

impl Album {
    /// Os presets destas posições.
    pub fn of(config: &Config, which: &[usize]) -> Album {
        let mut presets: Vec<Preset> = which.iter().filter_map(|i| config.presets.get(*i)).cloned().collect();
        // Em que ponto a animação estava não interessa a quem recebe.
        presets.iter_mut().flat_map(|p| &mut p.groups).for_each(|g| g.since = 0.0);
        let used = |id: u32| presets.iter().flat_map(|p| &p.groups).any(|g| g.scene.own == Some(id));
        let own = config.own.iter().filter(|o| used(o.id)).cloned().collect();
        Album { app: APP.into(), version: env!("CARGO_PKG_VERSION").into(), parts: config.parts.clone(), own, presets }
    }

    pub fn save(&self, path: &Path) -> Result<(), Fault> {
        let text = serde_json::to_vec_pretty(self).map_err(|_| Fault::Disk)?;
        std::fs::write(path, text).map_err(|_| Fault::Disk)
    }

    pub fn load(path: &Path) -> Result<Album, Fault> {
        if std::fs::metadata(path).map_err(|_| Fault::Disk)?.len() > LARGEST {
            return Err(Fault::Strange);
        }
        Album::read(&std::fs::read(path).map_err(|_| Fault::Disk)?)
    }

    fn read(bytes: &[u8]) -> Result<Album, Fault> {
        let whole: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| Fault::Strange)?;
        if whole["app"] != APP {
            return Err(Fault::Strange);
        }
        let newer = whole["version"].as_str().is_some_and(|v| is_newer(v, env!("CARGO_PKG_VERSION")));
        let album: Album = serde_json::from_value(whole).map_err(|_| if newer { Fault::Newer } else { Fault::Strange })?;
        if album.presets.is_empty() { Err(Fault::Strange) } else { Ok(album) }
    }
}

impl Config {
    /// Junta aos daqui os presets de um arquivo, sem trocar nenhum. Devolve quantos entraram.
    pub fn adopt(&mut self, mut album: Album) -> usize {
        // A mesma peça aqui: a de mesmo tipo e lugar, contando na mesma ordem.
        let place = |parts: &[Part], p: &Part| parts.iter().filter(|q| q.kind == p.kind && q.spot == p.spot).position(|q| q.id == p.id);
        let same = |p: &Part| {
            let at = place(&album.parts, p)?;
            let mut here = self.parts.iter().filter(|q| q.kind == p.kind && q.spot == p.spot);
            if p.kind == Kind::Plain { here.find(|q| q.first == p.first) } else { here.nth(at) }.map(|q| q.id)
        };
        let parts: Vec<(u32, u32)> = album.parts.iter().filter_map(|p| Some((p.id, same(p)?))).collect();
        let mut owns: Vec<(u32, u32)> = Vec::new();
        for mut own in album.own {
            own.fit();
            let old = own.id;
            // Reimportar o que já está aqui não faz uma cópia de cada efeito.
            if let Some(twin) = self.own.iter().find(|o| o.name == own.name && o.layers == own.layers) {
                owns.push((old, twin.id));
            } else if self.own.len() < MOST {
                own.id = self.own.iter().map(|o| o.id).max().unwrap_or(0) + 1;
                own.name = free(&own.name, |n| self.own.iter().any(|o| o.name == n));
                owns.push((old, own.id));
                self.own.push(own);
            }
        }
        let to = |list: &[(u32, u32)], id: u32| list.iter().find(|(old, _)| *old == id).map(|(_, new)| *new);
        album.presets.truncate(MOST.saturating_sub(self.presets.len()));
        let count = album.presets.len();
        for mut preset in album.presets {
            for g in &mut preset.groups {
                g.parts = g.parts.iter().filter_map(|id| to(&parts, *id)).collect();
                g.scene.own = g.scene.own.and_then(|id| to(&owns, id));
                g.level = g.level.min(100);
            }
            preset.name = free(&preset.name, |n| self.presets.iter().any(|p| p.name == n));
            self.presets.push(preset);
        }
        self.tidy();
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Spot;
    use crate::{Effect, State};

    /// Um PC com a memória numa cena própria e um efeito montado nas ventoinhas.
    fn sender() -> (Config, usize) {
        let mut c = Config::default();
        c.match_state(&State { sticks: vec![8, 8], graphics: 3, ..State::default() });
        let id = c.invent(None);
        let sticks: Vec<u32> = c.parts.iter().filter(|p| p.kind == Kind::Memory).map(|p| p.id).collect();
        c.join(&sticks).unwrap().scene.effect = Effect::Fire;
        c.groups[0].scene.own = Some(id);
        c.groups[0].since = 55.0;
        let at = c.keep();
        c.presets[at].name = "Sala".into();
        (c, at)
    }

    fn passed(album: &Album) -> Album {
        Album::read(&serde_json::to_vec(album).unwrap()).unwrap()
    }

    #[test]
    fn o_preset_chega_igual_num_pc_com_outros_numeros() {
        let (from, at) = sender();
        let album = passed(&Album::of(&from, &[at]));
        let mut to = Config::default();
        // Aqui as peças têm outros números e já existe outro efeito com aquele id.
        to.parts.iter_mut().for_each(|p| p.id += 100);
        to.groups[0].parts.iter_mut().for_each(|id| *id += 100);
        to.match_state(&State { sticks: vec![8, 8], ..State::default() });
        let taken = to.invent(None);
        to.own.last_mut().unwrap().name = "Outro".into();
        assert_eq!(to.adopt(album), 1);
        let p = to.presets.last().unwrap();
        assert_eq!((p.name.as_str(), p.groups.len()), ("Sala", 2));
        let kinds = |g: usize| p.groups[g].parts.iter().filter_map(|id| to.part(*id)).map(|p| p.kind).collect::<Vec<_>>();
        assert!(kinds(0).iter().all(|k| *k != Kind::Memory) && kinds(1) == [Kind::Memory; 2]);
        let own = p.groups[0].scene.own.unwrap();
        assert!(own != taken && to.own(own).unwrap().name == "Meu efeito 1");
        assert_eq!((p.groups[1].scene.effect, p.groups[0].since), (Effect::Fire, 0.0));
        assert_eq!(p.groups.iter().map(|g| g.parts.len()).sum::<usize>(), to.parts.len());
    }

    #[test]
    fn importar_de_novo_nao_troca_nada_nem_repete_o_efeito_montado() {
        let (mut c, at) = sender();
        let (before, owns) = (c.presets.clone(), c.own.len());
        let album = passed(&Album::of(&c, &[at, 0]));
        assert_eq!(c.adopt(album), 2);
        assert_eq!(c.presets[..before.len()], before);
        assert_eq!(c.own.len(), owns);
        assert_eq!(c.presets[before.len()..].iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Sala 2", "Arco-íris 2"]);
    }

    #[test]
    fn a_peca_que_nao_existe_aqui_fica_de_fora() {
        let (mut from, _) = sender();
        let id = from.plug_plain(2, true).unwrap();
        from.join(&[id]).unwrap().scene.effect = Effect::Flash;
        let at = from.keep();
        let mut to = Config::default();
        to.adopt(passed(&Album::of(&from, &[at])));
        let p = to.presets.last().unwrap();
        assert_eq!((p.groups.len(), to.parts.iter().any(|p| p.kind == Kind::Plain)), (1, false));
        assert_eq!(p.groups[0].parts.len(), to.parts.len());
        to.plug_plain(2, true);
        to.adopt(passed(&Album::of(&from, &[at])));
        assert!(to.presets.last().unwrap().groups.iter().any(|g| g.scene.effect == Effect::Flash));
        assert_eq!(to.parts[0].spot, Spot::Front);
    }

    #[test]
    fn arquivo_estranho_ou_de_versao_nova_e_recusado() {
        for text in ["", "{", "[]", "{}", r#"{"app":"Outro","version":"1","parts":[],"own":[],"presets":[]}"#, r#"{"app":"Kage RGB","version":"0.1.0"}"#] {
            assert_eq!(Album::read(text.as_bytes()), Err(Fault::Strange), "{text}");
        }
        let (c, at) = sender();
        let text = serde_json::to_string(&Album::of(&c, &[at])).unwrap();
        let strange = text.replace("\"fire\"", "\"do-futuro\"");
        assert_eq!(Album::read(strange.as_bytes()), Err(Fault::Strange));
        let future = strange.replace(&format!("\"version\":\"{}\"", env!("CARGO_PKG_VERSION")), "\"version\":\"99.0.0\"");
        assert_eq!(Album::read(future.as_bytes()), Err(Fault::Newer));
        assert_eq!(Album::read(serde_json::to_string(&Album::of(&c, &[])).unwrap().as_bytes()), Err(Fault::Strange));
        assert_eq!(Album::load(Path::new("Z:/nao/existe.kagergb")), Err(Fault::Disk));
    }

    #[test]
    fn nomes_vazios_e_compridos_sao_acertados() {
        assert_eq!(free("  ", |_| false), "Preset");
        assert_eq!(free(&"á".repeat(99), |_| false).chars().count(), NAME);
        assert_eq!(free("Mar", |n| n == "Mar" || n == "Mar 2"), "Mar 3");
    }
}
