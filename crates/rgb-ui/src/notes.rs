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
        version: "1.0.0",
        date: "31 de dezembro de 2026",
        title: "O computador em 3D, peça por peça, e janela mais leve",
        items: &[
            "O processador sai do soquete: na placa-mãe, clique nele. A alavanca levanta, ele solta a frente, depois a parte de trás, vem inteiro e só então gira até mostrar a gravação.",
            "Na placa-mãe também aparecem os pentes de memória, meio transparentes até o mouse passar neles. Do processador, dos SSDs e da memória, voltar leva a ela.",
            "Os dois SSDs refeitos a partir de fotos de todos os lados: o dissipador do Kingston com os canais, o alumínio escovado do XPG e, por trás, as etiquetas e a placa.",
            "Placa de vídeo redesenhada: casco facetado, aletas, tubos de calor, conectores, a cruz do processador gráfico e a chapa das saídas.",
            "Gabinete mais fiel: as dobradiças em metal preto polido, com o pino e os parafusos, a traseira com cada entrada no seu formato e as baias sem brecha.",
            "O gabinete visto por baixo não pisca mais quando a câmera se mexe.",
            "Os dois modos do carrossel aparecem funcionando na aba Presets, com o seu computador e os seus presets: na ordem ou em ordem sorteada. Clicar num deles escolhe.",
            "Janela bem mais leve: usa de um terço a metade do processador de antes, abre sem travar e para de desenhar quando outra janela a cobre. Esquecida atrás das outras, devolve a memória do computador em 3D.",
            "Dicas do mouse com o visual do programa: um balão com seta diz o que faz cada botão que só tem ícone.",
            "Kage e Kage RGB com o mesmo número: os dois chegam juntos à versão 1.0.0 e, daqui para frente, andam iguais.",
        ],
    },
    Note {
        version: "0.9.1",
        date: "30 de dezembro de 2026",
        title: "Presets em arquivo, pintura e mais conectores",
        items: &[
            "Presets em arquivo: salve um ou todos e importe em outro computador. Os efeitos que você montou vão junto.",
            "Pintar, um efeito novo: escolha a cor e pinte LED por LED, arrastando, nas memórias, nas ventoinhas e na placa de vídeo.",
            "Cores favoritas: a estrela guarda a cor de agora, e ela fica à mão em todos os efeitos, ao lado das cores prontas.",
            "As luzes se apagam quando o PC vai dormir e voltam com ele. O que fica ao desligar o PC agora se escolhe à parte.",
            "Memória mais firme: se o controle das luzes dela cair, o Kage RGB o chama de volta sozinho. Quando algo falta, a Montagem diz o que é.",
            "Conectores de 12 V: as fitas em LED_C1 e LED_C2 e o cooler em LED_CPU entram nos efeitos, cada um com uma cor por vez.",
            "Ordem das cores: se uma fita mostra as cores trocadas, duas perguntas na Montagem acertam.",
            "Teclas e atalhos: o G HUB, o Stream Deck ou um atalho do Windows trocam o preset e ligam ou desligam as luzes.",
            "Um efeito que segue o uso da placa de vídeo, a duração no Piscar e a sensibilidade ao som no editor de efeitos.",
        ],
    },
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
            "Velocidade das ventoinhas na B550M AORUS ELITE, só do normal para cima. A bomba do watercooler fica de fora.",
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
