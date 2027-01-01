//! Help window text: French
use crate::help::{Section, Ui};

pub const SECTIONS: &[Section] = &[
    Section {
        title: "Bases",
        items: &[
            "Chaque tableau s’ouvre dans sa propre fenêtre sans bordure sur le bureau, comme un pense-bête.",
            "Faites glisser la barre de titre pour déplacer une fenêtre. Survolez un bord ou un coin : il clignote, et le faire glisser redimensionne la fenêtre.",
            "Clic droit sur la barre de titre ou un espace vide pour le menu du tableau ; clic droit sur une note pour le menu de la note.",
            "Les notes sont liées entre parents et enfants pour former un flux. Faites glisser la ligne de titre d’une note pour la réordonner.",
            "Cliquez sur l’icône de notification pour ramener les tableaux au premier plan. Son menu propose : nouveau tableau, gestionnaire, ramener tous les tableaux à l’écran et quitter.",
        ],
    },
    Section {
        title: "Écrire",
        items: &[
            "Cliquez sur le texte pour le modifier sur place. La première ligne est le titre.",
            "Commencez une ligne par - * + = et une espace pour une liste (•) ; par ` ' ; et une espace pour une case à cocher (☐/☑).",
            "Entrée = nouvel élément (Maj+Entrée aussi par défaut ; dans Réglages, on peut en faire un saut de ligne dans l’élément), Tab / Maj+Tab = augmenter / réduire le retrait. Échap = terminer la saisie.",
            "Suppr à la fin d’un élément, ou Retour arrière au début du suivant, réunit les deux (la puce disparaît). Maj+Tab au début d’un élément de premier niveau en fait du texte simple.",
            "Collez des images avec Ctrl+V et déposez des fichiers sur un tableau. Écrivez @img1 ou @file1 dans le texte pour les citer.",
            "Cliquez sur une image du texte pour l’agrandir ; clic droit pour le menu des pièces jointes (copier, ouvrir, ouvrir le dossier, supprimer). Pendant la saisie, faites glisser une image pour la déplacer.",
            "Clic droit pendant la saisie : gras, italique, couleur et taille du texte, couper/copier/coller. Ctrl+B gras, Ctrl+I italique.",
            "Menu de la note › Police (chasse fixe coréenne ou latine, Gothique, Myeongjo, latin avec ou sans empattement). La police par défaut est dans Réglages.",
            "Menu de la note › Style Markdown : # titres, **gras**, *italique*, `code`, > citations et [texte](url) sont mis en forme pendant la frappe.",
            "Le curseur et une petite bulle indiquent la langue de saisie du clavier : anglais = curseur noir et ‘a’, autres langues = curseur bleu et un signe de la langue (ㄱ, あ, 中, я, ع, de …). Avec Verr. Maj, le curseur est plus épais.",
        ],
    },
    Section {
        title: "Apparence et fenêtres",
        items: &[
            "Couleur de fenêtre et fond des notes : pastilles de couleur du menu du clic droit ; la pastille arc-en-ciel permet n’importe quelle couleur. Le fond d’une note s’applique aussi à ses sous-notes.",
            "Menu de la note › ⇄ Déplacer ou copier vers un autre tableau : place la note (avec ses sous-notes) en bas d’un autre tableau. Une copie reçoit ses propres copies des pièces jointes. Le fond du tableau s’assombrit légèrement depuis la couleur choisie en haut à gauche vers le bas à droite.",
            "Le curseur de la barre de titre règle l’opacité. Les nouveaux tableaux reprennent la dernière opacité choisie.",
            "L’épingle tout à gauche de la barre de titre garde ce tableau au premier plan. Clic droit sur l’épingle active, ou Maj+clic (n’importe quel bouton) sur le tableau, pour le passer un instant derrière les autres fenêtres ; il revient 2 secondes après que la souris a quitté sa zone.",
            "Le bouton ^ à gauche de ＋ masque une barre de titre (celle du tableau ou d’une note dépliée). Survolez la fine bande restante pour la voir ; double-cliquez dessus pour la réafficher.",
            "Les fenêtres se collent aux autres tableaux et aux bords de l’écran quand on les dépose à proximité (désactivable dans Réglages).",
            "Le petit cercle sur la ligne de titre d’une note (ou Menu de la note › Réduire en bouton) transforme la note en petite étiquette en bas du tableau. Glisser les étiquettes réordonne aussi les notes ; double-clic pour remettre la note en place ; ▾ à gauche masque la rangée.",
            "Un tableau replié montre un cercle avec la première lettre de chaque note ; cliquez pour y aller. Clic droit sur ▶ pour un aperçu : le tableau se replie quand la souris s’éloigne, ou reste ouvert si vous cliquez sur une note.",
        ],
    },
    Section {
        title: "Capture d’écran",
        items: &[
            "Menu du clic droit › 📷 Capturer l’écran… : choisissez la zone (tout l’écran, rectangle, la fenêtre cliquée ou la dernière zone) et le délai (tout de suite, 1, 3, 5 ou 10 s), puis démarrez. Vos choix sont conservés pour la prochaine fois. Les tableaux se cachent pendant la capture. Pour enregistrer une zone ou une fenêtre, on la choisit d’abord, puis le compte à rebours commence.",
            "Les captures et GIF sont réunis dans une seule note ‘Captures’ par tableau. Faite pendant la saisie, l’image est aussi insérée au curseur de cette note (la supprimer à un endroit la retire des deux). Captures montre les vignettes côte à côte : clic pour voir le fichier dans son dossier (une fenêtre de l’Explorateur déjà ouverte passe devant), double-clic pour l’ouvrir. Clic droit › ‘Tout supprimer’ supprime aussi les fichiers. Ils se trouvent dans attachments/capture du dossier des données, avec des noms commençant par img1_, gif1_ ou vid1_. La note Captures ne peut pas être supprimée et reste cachée quand elle est vide. Les captures vont aussi dans le presse-papiers.",
            "🎞 Enregistrer l’écran… : choisissez le format (GIF ou MP4), la zone (tout l’écran, rectangle, dernière zone), les images par seconde et la durée, puis démarrez. ■ dans la petite fenêtre arrête plus tôt. MP4 utilise l’encodeur H.264 intégré à Windows ; sous Linux, ffmpeg doit être installé.",
            "Pendant le choix d’une zone, Échap ou clic droit = annuler.",
        ],
    },
    Section {
        title: "Ranger et conserver",
        items: &[
            "Gestionnaire : tableaux, carte des notes (flux par groupe), chronologie (par date), groupes, corbeille et réglages.",
            "Les notes supprimées restent dans la corbeille jusqu’à ‘Supprimer définitivement’.",
            "Menu du tableau › Exporter en Markdown.",
            "Réglages : langue (17 langues), lancement à l’ouverture de session, déplacement du dossier des données.",
        ],
    },
];

pub const KEYS: &[(&str, &str)] = &[
    ("Ctrl+N · Ctrl++ · double-clic dans le vide", "nouvelle note"),
    ("Enter", "modifier la note sélectionnée"),
    ("Ctrl+S · Ctrl+Enter", "enregistrer et fermer"),
    ("Ctrl+Shift+Enter", "enregistrer, fermer et replier le tableau"),
    ("F2", "renommer le tableau"),
    ("double-clic sur la barre de titre", "replier/déplier le tableau"),
    ("Maj+clic", "passer un tableau épinglé derrière un instant"),
    ("Ctrl+C / X / V / A / Z", "copier / couper / coller / tout sélectionner / annuler"),
    ("Ctrl+B / Ctrl+I", "gras / italique"),
    ("Esc", "terminer la saisie, fermer un menu ou une fenêtre, annuler un renommage ou une capture"),
    ("F1", "cette aide"),
];

pub const UI: Ui = Ui {
    title: "matdol memo — Aide",
    keys: "Raccourcis",
    data: "Vos données",
    saved_at: "Enregistré dans",
    backup: "Une sauvegarde est faite chaque jour (les 14 dernières sont gardées). Les fichiers des anciennes versions restent lisibles.",
    license: "Licence MIT",
    close: "Fermer",
};
