//! O que mudou em cada versão, para a tela Novidades. Fica dentro do programa, para abrir sem internet. Ao lançar uma versão, a
//! dela entra no topo, com o mesmo texto da página do GitHub.

pub struct Note {
    pub version: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub items: &'static [&'static str],
}

pub const NOTES: &[Note] = &[
    Note {
        version: "0.9.0",
        date: "30 de dezembro de 2026",
        title: "Atualização pelo app e Ajustes novos",
        items: &[
            "Atualização pelo próprio app: o Kage RGB procura versão nova ao abrir e a cada 12 horas e instala com um clique. Na tela, o seu computador começa apagado e as luzes acendem conforme ela chega.",
            "Aviso também com a janela fechada: a notificação do Windows traz os botões Instalar agora e Depois, que deixa o aviso para daqui a 3 dias.",
            "Instalação com volta garantida: cada arquivo é conferido e a versão nova é testada antes. Se ela não funcionar no seu PC, a de antes volta para o lugar.",
            "Cada efeito agora é uma fita de LEDs acesa, e os botões Gabinete, Memória e Placa de vídeo mostram a luz de cada um e levam até a peça.",
            "Ajustes em seções, com a miniatura de cada tema. Dá para seguir as cores do Windows, e a troca entre claro e escuro é suave.",
            "Brilho à noite numa fita de 24 horas, com as pontas que se arrastam, e o giro das ventoinhas em números grandes.",
            "Tela Novidades, com o que entrou em cada versão, no menu dos três pontinhos.",
            "Memórias redesenhadas no computador em 3D: as Asgard Loki W2 como elas são, com os losangos, a barra de luz e as travas do encaixe, na distância certa uma da outra.",
            "Processador e soquete AM4 redesenhados: a gravação da tampa, os 1.331 pinos embaixo e, na placa-mãe, o soquete aberto com a alavanca.",
            "Watercooler refeito: a bomba com a tampa em rampas, o lema em relevo e a águia do visor traço por traço, os cotovelos, o radiador com as abas e as ventoinhas com a etiqueta.",
        ],
    },
    Note {
        version: "0.8.0",
        date: "29 de dezembro de 2026",
        title: "Primeira versão",
        items: &[
            "O computador em 3D na tela, com a luz de cada peça como está no gabinete. Um clique isola o componente e mostra a ficha dele.",
            "56 efeitos, da cor fixa ao que segue a música, e um editor para montar os seus em até quatro camadas.",
            "Tudo junto, por grupo ou peça por peça, com brilho próprio e um brilho mais baixo à noite.",
            "Presets e carrossel, que troca de aparência sozinho mesmo com a janela fechada.",
            "Velocidade das ventoinhas na B550M AORUS ELITE, só do normal para cima.",
        ],
    },
];

#[cfg(test)]
mod tests {
    #[test]
    fn a_versao_de_agora_esta_no_topo_e_nenhuma_se_repete() {
        assert_eq!(super::NOTES[0].version, env!("CARGO_PKG_VERSION"));
        assert!(super::NOTES.windows(2).all(|n| rgb_core::release::is_newer(n[0].version, n[1].version)));
        assert!(super::NOTES.iter().all(|n| !n.items.is_empty() && !n.title.is_empty()));
    }
}
