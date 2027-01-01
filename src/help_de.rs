//! Help window text: German
use crate::help::{Section, Ui};

pub const SECTIONS: &[Section] = &[
    Section {
        title: "Grundlagen",
        items: &[
            "Jedes Board öffnet sich als eigenes randloses Fenster auf dem Desktop, wie ein Haftzettel.",
            "Titelleiste ziehen verschiebt ein Fenster. Auf einen Rand oder eine Ecke zeigen: Er blinkt, und Ziehen ändert die Größe.",
            "Rechtsklick auf die Titelleiste oder eine leere Stelle öffnet das Board-Menü, Rechtsklick auf eine Notiz das Notizmenü.",
            "Notizen sind als über- und untergeordnete Notizen zu einem Ablauf verbunden. Titelzeile einer Notiz ziehen ändert die Reihenfolge.",
            "Ein Klick auf das Symbol im Infobereich holt die Boards nach vorne. Sein Menü: neues Board, Verwaltung, alle Boards auf den Bildschirm holen, beenden.",
        ],
    },
    Section {
        title: "Schreiben",
        items: &[
            "Klick auf den Text bearbeitet ihn direkt. Die erste Zeile ist der Titel.",
            "Zeile mit - * + = und Leerzeichen beginnen für eine Liste (•), mit ` ' ; und Leerzeichen für ein Aufgabenkästchen (☐/☑).",
            "Enter = neuer Punkt (standardmäßig auch Umschalt+Enter; in den Einstellungen als Zeilenumbruch im Punkt wählbar), Tab / Umschalt+Tab = einrücken / ausrücken. Esc = Bearbeiten beenden.",
            "Entf am Ende eines Punkts oder Rücktaste am Anfang des nächsten verbindet beide (das Aufzählungszeichen entfällt). Umschalt+Tab am Anfang eines Punkts der obersten Ebene macht daraus einfachen Text.",
            "Bilder mit Strg+V einfügen, Dateien auf ein Board ziehen. Mit @img1 oder @file1 im Text zitieren.",
            "Klick auf ein Bild im Text zeigt es größer; Rechtsklick öffnet das Anhangmenü (kopieren, öffnen, Ordner öffnen, löschen). Beim Bearbeiten lässt sich ein Bild durch Ziehen versetzen.",
            "Rechtsklick beim Bearbeiten: fett, kursiv, Textfarbe und -größe, ausschneiden/kopieren/einfügen. Strg+B fett, Strg+I kursiv.",
            "Notizmenü › Schriftart (Festbreite Koreanisch oder Latein, Gothic, Myeongjo, Latein mit oder ohne Serifen). Die Standardschrift steht in den Einstellungen.",
            "Notizmenü › Markdown-Stil: # Titel, **fett**, *kursiv*, `Code`, > Zitate und [Text](URL) werden beim Tippen formatiert.",
            "Der Cursor und eine kleine Blase zeigen die aktuelle Eingabesprache: Englisch = schwarzer Cursor und ‘a’, andere Sprachen = blauer Cursor und ein Zeichen der Sprache (ㄱ, あ, 中, я, ع, de …). Bei Feststelltaste ist der Cursor dicker.",
        ],
    },
    Section {
        title: "Aussehen und Fenster",
        items: &[
            "Fensterfarbe und Notizhintergrund: Farbpunkte im Rechtsklickmenü; der Regenbogenpunkt erlaubt jede Farbe. Der Hintergrund einer Notiz gilt auch für ihre Unternotizen.",
            "Notizmenü › ⇄ In ein anderes Board verschieben oder kopieren: bringt die Notiz (mit Unternotizen) ans Ende eines anderen Boards. Eine Kopie erhält eigene Kopien der Anhänge. Der Boardhintergrund wird von der gewählten Farbe oben links nach unten rechts etwas dunkler.",
            "Der Schieberegler in der Titelleiste stellt die Deckkraft ein. Neue Boards übernehmen den zuletzt gewählten Wert.",
            "Die Nadel ganz links in der Titelleiste hält das Board im Vordergrund. Rechtsklick auf die gesetzte Nadel oder Umschalt+Klick (beide Tasten) irgendwo auf das Board schickt es kurz hinter andere Fenster; 2 Sekunden nachdem die Maus den Bereich verlässt, kommt es zurück.",
            "Der Knopf ^ links von ＋ blendet eine Titelleiste aus (die des Boards oder einer ausgeklappten Notiz). Auf den verbleibenden schmalen Streifen zeigen, um sie kurz zu sehen; Doppelklick darauf zeigt sie wieder dauerhaft.",
            "Fenster rasten an anderen Boards und Bildschirmrändern ein, wenn sie in der Nähe abgelegt werden (in den Einstellungen abschaltbar).",
            "Der kleine Kreis in der Titelzeile einer Notiz (oder Notizmenü › Als Knopf ablegen) macht aus der Notiz ein kleines Papierschild am unteren Rand. Schilder ziehen ordnet auch die Notizen um; Doppelklick bringt die Notiz zurück; ▾ links blendet die Reihe aus.",
            "Ein eingeklapptes Board zeigt je Notiz einen Kreis mit dem ersten Buchstaben; ein Klick springt zur Notiz. Rechtsklick auf ▶ zeigt kurz den Inhalt: Das Board klappt wieder ein, wenn die Maus es verlässt, oder bleibt offen, wenn Sie eine Notiz anklicken.",
        ],
    },
    Section {
        title: "Bildschirmaufnahme",
        items: &[
            "Rechtsklickmenü › 📷 Bildschirm aufnehmen…: Bereich (ganzer Bildschirm, Rechteck, angeklicktes Fenster oder letzter Bereich) und Startverzögerung (sofort, 1, 3, 5 oder 10 s) wählen, dann starten. Die Auswahl bleibt für das nächste Mal erhalten. Boards sind währenddessen ausgeblendet. Beim Aufzeichnen eines Bereichs oder Fensters wird erst gewählt, dann läuft die Verzögerung.",
            "Aufnahmen und GIFs sammeln sich in einer Notiz ‘Aufnahmen’ pro Board. Beim Bearbeiten kommt das Bild auch an die Cursorposition der Notiz (an einer Stelle löschen entfernt es an beiden). Aufnahmen zeigt Miniaturen nebeneinander: Klick zeigt die Datei im Ordner (ein bereits offenes Explorer-Fenster kommt nach vorne), Doppelklick öffnet sie. Rechtsklick › ‘Alle löschen’ löscht auch die Dateien. Sie liegen in attachments/capture im Datenordner und beginnen mit img1_, gif1_ oder vid1_. Die Notiz Aufnahmen lässt sich nicht löschen und ist leer unsichtbar. Aufnahmen kommen auch in die Zwischenablage.",
            "🎞 Bildschirm aufzeichnen…: Format (GIF oder MP4), Bereich (ganzer Bildschirm, Rechteck, letzter Bereich), Bilder pro Sekunde und Länge wählen, dann starten. ■ im kleinen Aufnahmefeld stoppt früher. MP4 nutzt den H.264-Encoder von Windows; unter Linux muss ffmpeg installiert sein.",
            "Beim Wählen eines Bereichs: Esc oder Rechtsklick = abbrechen.",
        ],
    },
    Section {
        title: "Ordnen und Aufbewahren",
        items: &[
            "Verwaltung: Boards, Notizkarte (Abläufe nach Gruppe), Zeitachse (nach Datum), Gruppen, Papierkorb und Einstellungen.",
            "Gelöschte Notizen bleiben im Papierkorb, bis Sie ‘Endgültig löschen’ wählen.",
            "Board-Menü › Als Markdown exportieren.",
            "Einstellungen: Sprache (17 Sprachen), Start beim Anmelden, Datenordner verschieben.",
        ],
    },
];

pub const KEYS: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · Doppelklick ins Leere", "neue Notiz"),
    ("Enter", "ausgewählte Notiz bearbeiten"),
    ("Ctrl+S · Ctrl+Enter", "speichern und schließen"),
    ("Ctrl+Shift+Enter", "speichern, schließen und Board einklappen"),
    ("F2", "Board umbenennen"),
    ("Doppelklick auf die Titelleiste", "Board ein-/ausklappen"),
    ("Umschalt+Klick", "angeheftetes Board kurz nach hinten schicken"),
    ("Ctrl+C / X / V / A / Z", "kopieren / ausschneiden / einfügen / alles auswählen / rückgängig"),
    ("Ctrl+B / Ctrl+I", "fett / kursiv"),
    ("Esc", "Bearbeiten beenden, Menü oder Fenster schließen, Umbenennen oder Aufnahme abbrechen"),
    ("F1", "diese Hilfe"),
];

pub const UI: Ui = Ui {
    title: "matdol memo — Hilfe",
    keys: "Tasten",
    data: "Ihre Daten",
    saved_at: "Gespeichert in",
    backup: "Einmal täglich wird eine Sicherung erstellt (die letzten 14 bleiben). Dateien älterer Versionen bleiben lesbar.",
    license: "MIT-Lizenz",
    close: "Schließen",
};
