//! A pesquisa da barra de título: efeitos, presets, peças e ajustes, sem ligar para acento nem maiúscula.

use rgb_core::release::Ask;
use rgb_core::{Config, Effect, Family};

use crate::catalog::ITEMS;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Found {
    Effect(Effect),
    Own(u32),
    Preset(usize),
    Part(u32),
    /// Um componente do computador, para ver a ficha dele.
    Item(usize),
    Page(i32),
    /// Uma seção dos Ajustes.
    Setting(i32),
    /// Uma tela que abre por cima: Atualizações ou Novidades.
    Ask(Ask),
}

pub struct Hit {
    pub what: Found,
    pub name: String,
    /// Onde fica, para quem lê a lista.
    pub place: String,
}

const MOST: usize = 10;
/// O que há em cada página, com outras palavras que a pessoa pode usar. As seções dos Ajustes, na ordem do menu delas.
const PLACES: [(&str, &str, Found); 21] = [
    ("Tema claro ou escuro", "aparencia cor janela windows sistema", Found::Setting(0)),
    ("Apagar com o monitor", "tela descanso desligar", Found::Setting(1)),
    ("Ao sair do Kage RGB", "fechar desligar", Found::Setting(1)),
    ("Ao desligar o PC", "sair apagar manter", Found::Setting(1)),
    ("Brilho à noite", "horario noturno escurecer intensidade", Found::Setting(1)),
    ("Velocidade das ventoinhas", "rotacao rpm acelerar cooler fan radiador temperatura", Found::Setting(2)),
    ("Onde a janela abre", "posicao centralizar", Found::Setting(3)),
    ("Tamanho da janela", "centralizar padrao maximizar", Found::Setting(3)),
    ("Iniciar com o Windows", "ligar boot começar", Found::Setting(4)),
    ("Ícone da bandeja", "relogio menu", Found::Setting(4)),
    ("Motor das luzes", "reiniciar", Found::Setting(4)),
    ("Pasta de dados", "configuração arquivo", Found::Setting(4)),
    ("Carrossel", "trocar sozinho alternar roda ordem sorteada aleatoria", Found::Page(3)),
    ("Importar presets", "arquivo abrir receber", Found::Page(3)),
    ("Exportar presets", "arquivo salvar compartilhar", Found::Page(3)),
    ("Ordem das cores", "trocada errada vermelho verde azul rgb grb montagem", Found::Page(1)),
    ("Conectores de 12 V", "led_c1 led_c2 led_cpu fita cooler montagem", Found::Page(1)),
    ("Conectores D_LED1 e D_LED2", "montagem cabo placa-mae", Found::Page(1)),
    ("Quantidade de LEDs", "montagem", Found::Page(1)),
    ("Controlador das ventoinhas", "repete sinal coolmoon montagem", Found::Page(1)),
    ("Memória RAM", "ativar pentes montagem", Found::Page(1)),
];

pub fn plain(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            '-' => ' ',
            c => c,
        })
        .collect()
}

/// Quão bem um nome responde: é ele mesmo, começa com o que se escreveu, uma palavra dele começa, ou só contém.
fn rank(name: &str, more: &str, wanted: &str) -> Option<u8> {
    let name = plain(name);
    if name == wanted {
        Some(0)
    } else if name.starts_with(wanted) {
        Some(1)
    } else if name.split([' ', ',']).any(|w| w.starts_with(wanted)) {
        Some(2)
    } else if name.contains(wanted) {
        Some(3)
    } else {
        plain(more).split(' ').any(|w| w.starts_with(wanted)).then_some(4)
    }
}

pub fn search(config: &Config, text: &str) -> Vec<Hit> {
    let wanted = plain(text.trim());
    if wanted.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(u8, Hit)> = Vec::new();
    let mut add = |what, name: &str, more: &str, place: &str| {
        if let Some(rank) = rank(name, more, &wanted) {
            hits.push((rank, Hit { what, name: name.into(), place: place.into() }));
        }
    };
    for own in &config.own {
        add(Found::Own(own.id), &own.name, "", "Meus efeitos");
    }
    for effect in Effect::ALL {
        let family = Family::ALL.iter().find(|(f, _)| *f == effect.family()).map_or("", |(_, n)| n);
        add(Found::Effect(effect), effect.traits().name, family, family);
    }
    for (i, p) in config.presets.iter().enumerate() {
        add(Found::Preset(i), &p.name, "", "Preset");
    }
    for p in &config.parts {
        let more = match p.kind {
            rgb_core::Kind::Fan => "ventoinha fan cooler",
            rgb_core::Kind::Pump => "watercooler aorus",
            rgb_core::Kind::Strip => "fita led",
            rgb_core::Kind::Memory => "ram pente asgard",
            rgb_core::Kind::Graphics => "gpu rtx pny",
            rgb_core::Kind::Plain => "fita 12v",
            rgb_core::Kind::Board => "",
        };
        add(Found::Part(p.id), &p.name, more, "Peça");
    }
    for (i, item) in ITEMS.iter().enumerate() {
        add(Found::Item(i), item.name, &format!("{} {}", item.kind, item.words), item.kind);
    }
    for (name, more, what) in PLACES {
        add(what, name, more, match what { Found::Page(1) => "Montagem", Found::Page(_) => "Presets", _ => "Ajustes" });
    }
    add(Found::Ask(Ask::Updates), "Atualizações", "versao nova atualizar update instalar", "Kage RGB");
    add(Found::Ask(Ask::News), "Novidades", "versao mudou historico", "Kage RGB");
    // Na mesma força, fica a ordem em que entraram.
    hits.sort_by_key(|(rank, _)| *rank);
    hits.into_iter().map(|(_, h)| h).take(MOST).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(text: &str) -> Vec<String> {
        search(&Config::default(), text).into_iter().map(|h| h.name).collect()
    }

    #[test]
    fn acha_sem_acento_e_com_outras_palavras() {
        assert_eq!(names("arco iris").first().map(String::as_str), Some("Arco-íris"));
        assert_eq!(names("Arco-Iris").first().map(String::as_str), Some("Arco-íris"));
        assert_eq!(names("PLASMA")[0], "Plasma");
        assert!(names("noite").contains(&"Brilho à noite".to_string()));
        assert!(names("ventoinha").contains(&"Exaustor".to_string()));
        assert!(names("fogo").iter().any(|n| n == "Fogo"));
        assert!(names("ssd").iter().filter(|n| n.contains("TB")).count() == 2);
        assert!(names("versao").contains(&"Atualizações".to_string()) && names("novi") == ["Novidades"]);
        assert!(names("5800").contains(&"AMD Ryzen 7 5800XT".to_string()));
        assert!(names("").is_empty() && names("   ").is_empty() && names("xyzxyz").is_empty());
        assert!(names("a").len() == MOST);
    }

    #[test]
    fn cada_ajuste_leva_a_secao_dele() {
        let section = |text: &str| search(&Config::default(), text).into_iter().find_map(|h| if let Found::Setting(at) = h.what { Some(at) } else { None });
        for (text, at) in [("tema", 0), ("aparência", 0), ("noite", 1), ("rpm", 2), ("tamanho da janela", 3), ("bandeja", 4)] {
            assert_eq!(section(text), Some(at), "{text}");
        }
        assert_eq!(section("carrossel"), None);
    }

    #[test]
    fn quem_comeca_com_o_texto_vem_antes() {
        let list = names("co");
        let at = |n: &str| list.iter().position(|v| v == n);
        assert!(at("Cometa") < at("Ciclo de cores") || at("Ciclo de cores").is_none());
        assert!(list[0].to_lowercase().starts_with("co"));
    }
}
