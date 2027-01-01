//! Help window text: Portuguese
use crate::help::{Section, Ui};

pub const SECTIONS: &[Section] = &[
    Section {
        title: "Noções básicas",
        items: &[
            "Cada quadro abre em sua própria janela sem bordas na área de trabalho, como um lembrete adesivo.",
            "Arraste a barra de título para mover a janela. Aponte para uma borda ou canto: ele pisca, e arrastá-lo muda o tamanho.",
            "Clique direito na barra de título ou em um espaço vazio abre o menu do quadro; em uma nota, o menu da nota.",
            "As notas se ligam como principais e subnotas, formando um fluxo. Arraste a linha do título de uma nota para reordená-la.",
            "Clique no ícone da bandeja para trazer os quadros para a frente. O menu da bandeja tem novo quadro, gerenciador, trazer todos os quadros para dentro da tela e sair.",
        ],
    },
    Section {
        title: "Escrever",
        items: &[
            "Clique no texto para editar ali mesmo. A primeira linha é o título.",
            "Comece a linha com - * + = e um espaço para uma lista (•); com ` ' ; e um espaço para uma caixa de tarefa (☐/☑).",
            "Enter = novo item (Shift+Enter também, por padrão; em Configurações pode virar quebra de linha no item), Tab / Shift+Tab = aumentar / diminuir recuo. Esc = parar de editar.",
            "Delete no fim de um item, ou Backspace no início do próximo, junta os dois (o marcador some). Shift+Tab no início de um item do primeiro nível o transforma em texto simples.",
            "Cole imagens com Ctrl+V e solte arquivos em um quadro. Escreva @img1 ou @file1 no texto para citá-los.",
            "Clique em uma imagem do texto para vê-la maior; clique direito para o menu do anexo (copiar, abrir, abrir pasta, excluir). Ao editar, arraste a imagem para movê-la.",
            "Clique direito ao editar: negrito, itálico, cor e tamanho do texto, recortar/copiar/colar. Ctrl+B negrito, Ctrl+I itálico.",
            "Menu da nota › Fonte (monoespaçada coreana ou latina, Gothic, Myeongjo, latina com ou sem serifa). A fonte padrão fica em Configurações.",
            "Menu da nota › Estilo Markdown: # títulos, **negrito**, *itálico*, `código`, > citações e [texto](url) ganham estilo enquanto você digita.",
            "O cursor e um balãozinho mostram o idioma atual do teclado: inglês = cursor preto e ‘a’; outros idiomas = cursor azul e um sinal do idioma (ㄱ, あ, 中, я, ع, de …). Com Caps Lock, o cursor fica mais grosso.",
        ],
    },
    Section {
        title: "Aparência e janelas",
        items: &[
            "Cor da janela e fundo da nota: pontos de cor no menu do botão direito; o ponto arco-íris permite qualquer cor. O fundo de uma nota também vale para suas subnotas.",
            "Menu da nota › ⇄ Mover ou copiar para outro quadro: leva a nota (com subnotas) para o fim de outro quadro. A cópia recebe cópias próprias dos anexos. O fundo do quadro escurece um pouco da cor escolhida, no alto à esquerda, até embaixo à direita.",
            "O controle deslizante da barra de título ajusta a opacidade. Novos quadros usam a última opacidade escolhida.",
            "O alfinete à esquerda da barra de título mantém o quadro no topo. Clique direito no alfinete ativo, ou Shift+clique (qualquer botão) em qualquer parte do quadro, para enviá-lo para trás por um momento; ele volta 2 segundos depois que o mouse sai da área.",
            "O botão ^ à esquerda de ＋ oculta uma barra de título (do quadro ou de uma nota expandida). Aponte para a faixa fina que resta para espiar; clique duplo nela para mostrar a barra de novo.",
            "As janelas se encaixam em outros quadros e nas bordas da tela quando soltas por perto (pode ser desligado em Configurações).",
            "O pequeno círculo na linha do título de uma nota (ou Menu da nota › Recolher como botão) transforma a nota em uma etiqueta de papel embaixo do quadro. Arrastar etiquetas também reordena as notas; clique duplo devolve a nota ao lugar; ▾ à esquerda oculta a fileira.",
            "Um quadro recolhido mostra um círculo com a primeira letra de cada nota; clique para ir até ela. Clique direito em ▶ para espiar: o quadro se recolhe quando o mouse sai, ou fica aberto se você clicar em uma nota.",
        ],
    },
    Section {
        title: "Captura de tela",
        items: &[
            "Menu do botão direito › 📷 Capturar tela…: escolha a área (tela inteira, retângulo, a janela clicada ou a última área) e o atraso (agora, 1, 3, 5 ou 10 s), e comece. As escolhas ficam guardadas para a próxima vez. Os quadros se escondem durante a captura. Ao gravar uma área ou janela, você escolhe primeiro e depois começa a contagem.",
            "Capturas e GIFs ficam reunidos em uma única nota ‘Capturas’ por quadro. Feita durante a edição, a imagem também entra no cursor daquela nota (excluir em um lugar remove dos dois). Capturas mostra miniaturas lado a lado: clique para mostrar o arquivo na pasta (uma janela do Explorador já aberta vem para a frente), clique duplo para abrir. Clique direito › ‘Excluir tudo’ exclui os arquivos também. Eles ficam em attachments/capture na pasta de dados, com nomes que começam com img1_, gif1_ ou vid1_. A nota Capturas não pode ser excluída e fica oculta quando vazia. As capturas também vão para a área de transferência.",
            "🎞 Gravar tela…: escolha o formato (GIF ou MP4), a área (tela inteira, retângulo, última área), os quadros por segundo e a duração, e comece. ■ na caixinha de gravação para antes. O MP4 usa o codificador H.264 do Windows; no Linux é preciso ter o ffmpeg instalado.",
            "Ao escolher uma área, Esc ou clique direito = cancelar.",
        ],
    },
    Section {
        title: "Organizar e guardar",
        items: &[
            "Gerenciador: quadros, mapa de notas (fluxos por grupo), linha do tempo (por data), grupos, lixeira e configurações.",
            "As notas excluídas ficam na lixeira até você usar ‘Excluir definitivamente’.",
            "Menu do quadro › Exportar como Markdown.",
            "Configurações: idioma (17 idiomas), iniciar com o login, mover a pasta de dados.",
        ],
    },
];

pub const KEYS: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · clique duplo no vazio", "nova nota"),
    ("Enter", "editar a nota selecionada"),
    ("Ctrl+S · Ctrl+Enter", "salvar e fechar"),
    ("Ctrl+Shift+Enter", "salvar, fechar e recolher o quadro"),
    ("F2", "renomear o quadro"),
    ("clique duplo na barra de título", "recolher/expandir o quadro"),
    ("Shift+clique", "enviar um quadro fixado para trás por um momento"),
    ("Ctrl+C / X / V / A / Z", "copiar / recortar / colar / selecionar tudo / desfazer"),
    ("Ctrl+B / Ctrl+I", "negrito / itálico"),
    ("Esc", "parar de editar, fechar menu ou janela, cancelar renomeação ou captura"),
    ("F1", "esta ajuda"),
];

pub const UI: Ui = Ui {
    title: "matdol memo — Ajuda",
    keys: "Atalhos",
    data: "Seus dados",
    saved_at: "Salvo em",
    backup: "Um backup é feito por dia (os últimos 14 são mantidos). Arquivos de versões antigas continuam sendo lidos.",
    license: "Licença MIT",
    close: "Fechar",
};
