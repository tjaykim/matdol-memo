//! Help window text: Italian
use crate::help::{Section, Ui};

pub const SECTIONS: &[Section] = &[
    Section {
        title: "Nozioni di base",
        items: &[
            "Ogni bacheca si apre in una propria finestra senza bordi sul desktop, come un foglietto adesivo.",
            "Trascina la barra del titolo per spostare la finestra. Punta un bordo o un angolo: lampeggia e, trascinandolo, cambia la dimensione.",
            "Clic destro sulla barra del titolo o su uno spazio vuoto per il menu della bacheca; clic destro su una nota per il menu della nota.",
            "Le note si collegano come principali e sottonote formando un flusso. Trascina la riga del titolo di una nota per riordinarla.",
            "Fai clic sull’icona nell’area di notifica per portare le bacheche in primo piano. Il suo menu contiene nuova bacheca, gestione, riporta tutte le bacheche sullo schermo ed esci.",
        ],
    },
    Section {
        title: "Scrivere",
        items: &[
            "Fai clic sul testo per modificarlo sul posto. La prima riga è il titolo.",
            "Inizia una riga con - * + = e uno spazio per un elenco (•); con ` ' ; e uno spazio per una casella di attività (☐/☑).",
            "Invio = nuova voce (anche Maiusc+Invio, di norma; nelle Impostazioni può diventare un a capo nella voce), Tab / Maiusc+Tab = aumenta / riduci rientro. Esc = termina la modifica.",
            "Canc alla fine di una voce, o Backspace all’inizio della successiva, unisce le due voci (il punto elenco sparisce). Maiusc+Tab all’inizio di una voce di primo livello la trasforma in testo semplice.",
            "Incolla le immagini con Ctrl+V e rilascia i file su una bacheca. Scrivi @img1 o @file1 nel testo per citarli.",
            "Fai clic su un’immagine nel testo per ingrandirla; clic destro per il menu dell’allegato (copia, apri, apri cartella, elimina). Durante la modifica trascina un’immagine per spostarla.",
            "Clic destro durante la modifica: grassetto, corsivo, colore e dimensione del testo, taglia/copia/incolla. Ctrl+B grassetto, Ctrl+I corsivo.",
            "Menu della nota › Carattere (monospazio coreano o latino, Gothic, Myeongjo, latino con o senza grazie). Il carattere predefinito è nelle Impostazioni.",
            "Menu della nota › Stile Markdown: # titoli, **grassetto**, *corsivo*, `codice`, > citazioni e [testo](url) prendono forma mentre scrivi.",
            "Il cursore e un piccolo fumetto mostrano la lingua di immissione: inglese = cursore nero e ‘a’, altre lingue = cursore blu e un segno della lingua (ㄱ, あ, 中, я, ع, de …). Con Bloc Maiusc il cursore è più spesso.",
        ],
    },
    Section {
        title: "Aspetto e finestre",
        items: &[
            "Colore della finestra e sfondo della nota: puntini di colore nel menu del clic destro; quello arcobaleno permette qualsiasi colore. Lo sfondo di una nota vale anche per le sue sottonote.",
            "Menu della nota › ⇄ Sposta o copia in un’altra bacheca: porta la nota (con le sottonote) in fondo a un’altra bacheca. La copia riceve copie proprie degli allegati. Lo sfondo della bacheca si scurisce un po’ dal colore scelto in alto a sinistra verso il basso a destra.",
            "Il cursore nella barra del titolo regola l’opacità. Le nuove bacheche usano l’ultima opacità scelta.",
            "La puntina all’estrema sinistra della barra del titolo tiene la bacheca in primo piano. Clic destro sulla puntina attiva, o Maiusc+clic (qualsiasi pulsante) in un punto della bacheca, per mandarla dietro alle altre finestre per un attimo; torna davanti 2 secondi dopo che il mouse lascia la sua area.",
            "Il pulsante ^ a sinistra di ＋ nasconde una barra del titolo (della bacheca o di una nota espansa). Punta la striscia sottile rimasta per vederla; doppio clic su di essa per mostrarla di nuovo.",
            "Le finestre si agganciano ad altre bacheche e ai bordi dello schermo se rilasciate vicino (si può disattivare nelle Impostazioni).",
            "Il cerchietto nella riga del titolo di una nota (o Menu della nota › Riduci a pulsante) trasforma la nota in una piccola etichetta in fondo alla bacheca. Trascinando le etichette si riordinano anche le note; doppio clic rimette la nota al suo posto; ▾ a sinistra nasconde la fila.",
            "Una bacheca compressa mostra un cerchio con la prima lettera di ogni nota; fai clic per raggiungerla. Clic destro su ▶ per sbirciare: la bacheca si richiude quando il mouse esce, o resta aperta se fai clic su una nota.",
        ],
    },
    Section {
        title: "Cattura dello schermo",
        items: &[
            "Menu del clic destro › 📷 Cattura schermo…: scegli l’area (schermo intero, rettangolo, la finestra su cui fai clic o l’ultima area) e il ritardo (subito, 1, 3, 5 o 10 s), poi avvia. Le scelte restano per la volta successiva. Le bacheche si nascondono durante la cattura. Quando registri un’area o una finestra, prima la scegli e poi parte il conto alla rovescia.",
            "Catture e GIF si raccolgono in un’unica nota ‘Catture’ per bacheca. Se fatta durante la modifica, l’immagine entra anche nel punto del cursore di quella nota (eliminandola in un posto sparisce da entrambi). Catture mostra le miniature affiancate: clic per mostrare il file nella cartella (una finestra di Esplora file già aperta passa davanti), doppio clic per aprirlo. Clic destro › ‘Elimina tutto’ elimina anche i file. I file sono in attachments/capture nella cartella dati, con nomi che iniziano con img1_, gif1_ o vid1_. La nota Catture non si può eliminare ed è nascosta quando è vuota. Le catture vanno anche negli appunti.",
            "🎞 Registra schermo…: scegli formato (GIF o MP4), area (schermo intero, rettangolo, ultima area), fotogrammi al secondo e durata, poi avvia. ■ nel piccolo riquadro ferma prima. MP4 usa il codificatore H.264 integrato in Windows; su Linux serve ffmpeg installato.",
            "Mentre scegli un’area, Esc o clic destro = annulla.",
        ],
    },
    Section {
        title: "Ordinare e conservare",
        items: &[
            "Gestione: bacheche, mappa delle note (flussi per gruppo), cronologia (per data), gruppi, cestino e impostazioni.",
            "Le note eliminate restano nel cestino finché non usi ‘Elimina definitivamente’.",
            "Menu della bacheca › Esporta in Markdown.",
            "Impostazioni: lingua (17 lingue), avvio all’accesso, spostamento della cartella dati.",
        ],
    },
];

pub const KEYS: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · doppio clic nel vuoto", "nuova nota"),
    ("Enter", "modifica la nota selezionata"),
    ("Ctrl+S · Ctrl+Enter", "salva e chiudi"),
    ("Ctrl+Shift+Enter", "salva, chiudi e comprimi la bacheca"),
    ("F2", "rinomina la bacheca"),
    ("doppio clic sulla barra del titolo", "comprimi/espandi la bacheca"),
    ("Maiusc+clic", "manda dietro per un attimo una bacheca fissata"),
    ("Ctrl+C / X / V / A / Z", "copia / taglia / incolla / seleziona tutto / annulla"),
    ("Ctrl+B / Ctrl+I", "grassetto / corsivo"),
    ("Esc", "termina la modifica, chiudi menu o finestra, annulla rinomina o cattura"),
    ("F1", "questa guida"),
];

pub const UI: Ui = Ui {
    title: "matdol memo — Guida",
    keys: "Tasti",
    data: "I tuoi dati",
    saved_at: "Salvati in",
    backup: "Viene fatto un backup al giorno (si conservano gli ultimi 14). I file delle versioni precedenti restano leggibili.",
    license: "Licenza MIT",
    close: "Chiudi",
};
