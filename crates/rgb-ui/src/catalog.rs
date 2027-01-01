//! O que há dentro do gabinete: a marca, a ficha e de onde se olha cada componente quando ele aparece sozinho.
//!
//! As fichas vêm das páginas dos fabricantes; as ligações dos SSDs e a versão da BIOS, do próprio Windows deste PC.

use rgb_model::{Camera, V3};

pub struct Item {
    pub kind: &'static str,
    pub name: &'static str,
    pub specs: &'static [(&'static str, &'static str)],
    /// As peças do modelo que aparecem. Das ventoinhas do gabinete, só a escolhida.
    pub pieces: &'static [&'static str],
    pub camera: Camera,
    /// Fica para dentro da porta de vidro.
    pub inside: bool,
    /// Outras palavras que a pesquisa entende.
    pub words: &'static str,
}

const fn from(target: V3, around: f32, above: f32, distance: f32) -> Camera {
    Camera { target, around, above, distance }
}

/// O lugar das ventoinhas do gabinete na lista.
pub const FANS: usize = 9;

pub const ITEMS: [Item; 11] = [
    Item {
        kind: "Gabinete",
        name: "MSI MPG VELOX 100R",
        specs: &[
            ("Tamanho", "474 × 231 × 490 mm"),
            ("Peso", "8,64 kg"),
            ("Placa-mãe", "ATX, Micro ATX ou Mini ITX"),
            ("Radiador", "Até 360 mm em cima ou na frente"),
            ("Vidro", "Temperado, 3 mm, com dobradiça"),
        ],
        pieces: &["gabinete", "cobertura", "painel", "tampa", "porta", "faixa"],
        camera: from([0.0, 0.0, 205.0], 32.0, 11.0, 1520.0),
        inside: false,
        words: "case torre msi",
    },
    Item {
        kind: "Placa-mãe",
        name: "Gigabyte B550M AORUS ELITE",
        specs: &[
            ("Soquete", "AM4, chipset AMD B550"),
            ("Memória", "4 encaixes DDR4, até 128 GB"),
            ("SSD", "2 encaixes M.2: PCIe 4.0 x4 e 3.0 x2"),
            ("Formato", "Micro ATX, 244 × 244 mm"),
            ("BIOS", "F22d"),
            ("Luz", "Não tem LED próprio. O gabinete acende pelos conectores dela."),
        ],
        pieces: &["placa-mae", "alavanca", "ssd kingston", "ssd xpg"],
        camera: from([-108.0, 58.0, 291.0], 18.0, 12.0, 690.0),
        inside: true,
        words: "motherboard aorus mobo",
    },
    Item {
        kind: "Processador",
        name: "AMD Ryzen 7 5800XT",
        specs: &[("Núcleos", "8, com 16 threads"), ("Velocidade", "3,8 GHz, até 4,8 GHz"), ("Cache L3", "32 MB"), ("Consumo", "105 W"), ("Arquitetura", "Zen 3, 7 nm"), ("Soquete", "AM4, com 1.331 pinos")],
        pieces: &["processador"],
        // Ele sai do soquete e fica 36 mm à frente da placa-mãe (`OUT`, no stage.rs).
        camera: from([-106.2, 29.0, 331.0], 16.0, 14.0, 165.0),
        inside: true,
        words: "cpu ryzen amd",
    },
    Item {
        kind: "Watercooler",
        name: "AORUS WATERFORCE II 360",
        specs: &[("Bomba", "72,8 × 72,8 × 65,1 mm, com base de cobre"), ("Radiador", "360 mm (394 × 119 × 27)"), ("Ventoinhas", "3 de 120 mm"), ("Rotação", "800 a 2.300 rpm"), ("Ruído", "12,8 a 36,9 dBA"), ("Luz", "Visor da bomba e as três ventoinhas")],
        pieces: &["bomba", "tubos", "radiador", "radiador-1", "radiador-2", "radiador-3", "pas radiador-1", "pas radiador-2", "pas radiador-3"],
        camera: from([-24.0, 4.0, 364.0], -20.0, -12.0, 740.0),
        inside: true,
        words: "water cooler bomba radiador agua aio",
    },
    Item {
        kind: "Memória RAM",
        name: "Asgard Loki W2 RGB",
        specs: &[("Total", "32 GB (4 × 8 GB)"), ("Velocidade", "DDR4 a 3.200 MHz"), ("Latência", "CL18 (18-22-22-42)"), ("Dissipador", "Alumínio, com a barra de luz em cima"), ("Modelo", "VMA45UG-MEC1U2AW2"), ("Luz", "8 LEDs em cada pente")],
        pieces: &["memoria-1", "memoria-2", "memoria-3", "memoria-4"],
        camera: from([-35.0, 46.0, 333.0], 36.0, 16.0, 430.0),
        inside: true,
        words: "ram pente asgard loki ddr4",
    },
    Item {
        kind: "Placa de vídeo",
        name: "PNY GeForce RTX 4070 Ti XLR8",
        specs: &[("Memória", "12 GB GDDR6X, 192 bits"), ("Núcleos", "7.680 CUDA"), ("Consumo", "285 W"), ("Energia", "Conector de 16 pinos"), ("Tamanho", "332 × 137 × 67 mm"), ("Luz", "3 zonas: letreiro e braços")],
        pieces: &["placa de video", "pas placa-1", "pas placa-2", "pas placa-3"],
        camera: from([-61.0, -5.0, 203.0], -20.0, -20.0, 800.0),
        inside: true,
        words: "gpu rtx nvidia placa-de-video",
    },
    Item {
        kind: "SSD",
        name: "Kingston FURY Renegade 2 TB",
        specs: &[("Leitura", "Até 7.300 MB/s"), ("Gravação", "Até 7.000 MB/s"), ("Ligação", "PCIe 4.0 x4, no encaixe de cima"), ("Tamanho", "80 × 23,7 × 10,5 mm, com dissipador")],
        pieces: &["ssd kingston"],
        camera: from([-123.0, 66.0, 249.0], 18.0, 22.0, 200.0),
        inside: true,
        words: "nvme m.2 disco armazenamento",
    },
    Item {
        kind: "SSD",
        name: "XPG GAMMIX S11 Pro 1 TB",
        specs: &[("Leitura", "Até 3.500 MB/s"), ("Gravação", "Até 3.000 MB/s"), ("Ligação", "PCIe 3.0 x4. O encaixe de baixo da placa-mãe usa x2"), ("Tamanho", "M.2 de 80 mm, com dissipador")],
        pieces: &["ssd xpg"],
        camera: from([-114.0, 66.0, 209.5], 18.0, 22.0, 200.0),
        inside: true,
        words: "nvme m.2 disco armazenamento adata",
    },
    Item {
        kind: "Fonte",
        name: "Galax Omega GLX850",
        specs: &[("Potência", "850 W"), ("Selo", "80 Plus Gold"), ("Cabos", "Modulares"), ("Tamanho", "140 × 150 × 86 mm"), ("Luz", "Não tem")],
        pieces: &["fonte"],
        camera: from([-157.0, -3.0, 44.0], 34.0, 20.0, 450.0),
        inside: true,
        words: "psu energia alimentacao",
    },
    Item {
        kind: "Ventoinha",
        name: "GameMax FN12 Rainbow-D",
        specs: &[("Rotação", "1.100 rpm"), ("Vento", "36 CFM"), ("Tamanho", "120 × 120 × 25 mm"), ("Mancal", "Hidráulico"), ("Luz", "Anel de 8 arcos, miolo e laterais"), ("No gabinete", "8: 3 na frente, 2 na lateral, 2 embaixo e 1 atrás")],
        pieces: &[
            "frente-1", "frente-2", "frente-3", "lado-1", "lado-2", "baixo-1", "baixo-2", "tras", "pas frente-1", "pas frente-2", "pas frente-3", "pas lado-1", "pas lado-2", "pas baixo-1", "pas baixo-2",
            "pas tras",
        ],
        camera: from([199.0, 0.0, 236.0], 58.0, 10.0, 350.0),
        inside: false,
        words: "fan cooler game max exaustor",
    },
    Item {
        kind: "Suporte da placa de vídeo",
        name: "Pichau SPV-50",
        specs: &[("Altura", "De 145 a 195 mm"), ("Material", "Aço, com almofadas de borracha"), ("Peso", "130 g")],
        pieces: &["suporte"],
        camera: from([75.0, -58.0, 164.0], 32.0, 13.0, 440.0),
        inside: true,
        words: "apoio gpu holder",
    },
];

/// Onde está cada ventoinha do gabinete, e de que lado se olha para ver a frente dela.
const PLACES: [(&str, V3, f32, f32); 8] = [
    ("frente-1", [199.0, 0.0, 356.5], 58.0, 10.0),
    ("frente-2", [199.0, 0.0, 236.0], 58.0, 10.0),
    ("frente-3", [199.0, 0.0, 115.5], 58.0, 10.0),
    ("lado-1", [97.5, 66.0, 333.0], -32.0, 10.0),
    ("lado-2", [97.5, 66.0, 211.0], -32.0, 10.0),
    ("baixo-1", [-141.5, -26.0, 112.0], -24.0, -34.0),
    ("baixo-2", [-18.5, -26.0, 112.0], -24.0, -34.0),
    ("tras", [-215.0, -36.0, 335.0], 58.0, 10.0),
];

/// De qual componente é uma peça do modelo. Os cabos não são de nenhum.
pub fn item_of(piece: &str) -> Option<usize> {
    // As peças sozinhas vêm antes do conjunto em que também aparecem: o SSD é o SSD, e não a placa-mãe.
    let alone = ITEMS.iter().position(|i| i.pieces.len() == 1 && i.pieces[0] == piece);
    alone.or_else(|| ITEMS.iter().position(|i| i.pieces.contains(&piece)))
}

/// Um componente em foco: qual é, e qual das ventoinhas, se for uma do gabinete.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Focus {
    pub item: usize,
    pub fan: Option<&'static str>,
}

impl Focus {
    pub fn on(piece: &str) -> Option<Focus> {
        let item = item_of(piece)?;
        let bare = piece.trim_start_matches("pas ");
        let fan = PLACES.iter().map(|(n, ..)| *n).find(|n| *n == bare);
        Some(Focus { item, fan: fan.filter(|_| item == FANS) })
    }

    pub fn item(item: usize) -> Focus {
        Focus { item, fan: (item == FANS).then_some("frente-2") }
    }

    /// Para onde se volta dele: o processador e os SSDs moram na placa-mãe. Dos outros, volta-se ao gabinete.
    pub fn home(&self) -> Option<Focus> {
        matches!(ITEMS[self.item].kind, "Processador" | "SSD").then(|| Focus::on("placa-mae")).flatten()
    }

    pub fn camera(&self) -> Camera {
        let usual = ITEMS[self.item].camera;
        let place = self.fan.and_then(|f| PLACES.iter().find(|(n, ..)| *n == f));
        place.map_or(usual, |&(_, target, around, above)| Camera { target, around, above, ..usual })
    }

    /// A porta precisa abrir para se chegar nele.
    pub fn inside(&self) -> bool {
        self.fan.map_or(ITEMS[self.item].inside, |f| !f.starts_with("frente"))
    }

    pub fn shows(&self, piece: &str) -> bool {
        match self.fan {
            Some(fan) => piece.trim_start_matches("pas ") == fan,
            None => ITEMS[self.item].pieces.contains(&piece),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn do_processador_e_dos_ssds_se_volta_para_a_placa_mae() {
        let board = Focus::on("placa-mae").unwrap();
        for piece in ["processador", "ssd kingston", "ssd xpg"] {
            assert_eq!(Focus::on(piece).unwrap().home(), Some(board), "{piece}");
        }
        let others = (0..ITEMS.len()).map(Focus::item).filter(|f| f.home().is_none()).count();
        assert_eq!(others, ITEMS.len() - 3);
        assert_eq!(board.home(), None);
    }

    #[test]
    fn cada_peca_leva_ao_componente_certo() {
        for (piece, kind) in [("ssd xpg", "SSD"), ("processador", "Processador"), ("placa-mae", "Placa-mãe"), ("tubos", "Watercooler"), ("pas radiador-2", "Watercooler"), ("memoria-3", "Memória RAM"), ("pas placa-1", "Placa de vídeo"), ("suporte", "Suporte da placa de vídeo")] {
            assert_eq!(ITEMS[item_of(piece).unwrap()].kind, kind, "{piece}");
        }
        assert_eq!(item_of("cabos"), None);
        assert_eq!(ITEMS[item_of("ssd xpg").unwrap()].name, "XPG GAMMIX S11 Pro 1 TB");
        assert_eq!(ITEMS[FANS].kind, "Ventoinha");
    }

    #[test]
    fn de_uma_ventoinha_so_aparece_ela() {
        let focus = Focus::on("pas lado-1").unwrap();
        assert!(focus.shows("lado-1") && focus.shows("pas lado-1") && !focus.shows("lado-2") && focus.inside());
        assert!(!Focus::on("frente-3").unwrap().inside());
        assert!(PLACES.iter().all(|(n, ..)| Focus::on(n).unwrap().fan == Some(*n)));
    }
}
