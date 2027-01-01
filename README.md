# Medusa

**Capturez une fenêtre Windows sans la déplacer.** Appuyez sur **Alt gauche + 4**, survolez la fenêtre voulue et cliquez. Collez ensuite l’image avec **Ctrl + V**.

Windows x64 | Rust et Win32 | Français et anglais | Version 1.3.0

[Installation](#installation) - [Prise en main](#prise-en-main) - [Réglages](#réglages) - [Dépannage](#dépannage) - [Développement](#développement) - [Historique](CHANGELOG.md)

## Installation

1. Si vous disposez de l’installateur, vérifiez son origine et son empreinte avant de lancer `Medusa 1.3.0.exe`. Conservez son nom. La distribution personnelle n’est pas signée. Le dépôt contient les sources et les tests. Pour produire l’exécutable, consultez [Développement](#développement).
2. Fermez la fenêtre des réglages si une version précédente fonctionne déjà. Lancez l’installateur avec votre compte Windows habituel.
3. Repérez l’œil dans la zone de notification, éventuellement sous la flèche des icônes masquées. Ouvrez les réglages pour vérifier la version. L’application démarre à l’ouverture de votre session.

| Élément | Emplacement |
| --- | --- |
| Programme | `%LOCALAPPDATA%\Programs\Medusa\Medusa.exe` |
| Préférences | `%LOCALAPPDATA%\Medusa\settings.dat` |
| Lancement automatique | `Win + R`, puis `shell:startup`, raccourci `Medusa.lnk` |

## Prise en main

Pour illustrer une procédure, ouvrez par exemple la Calculatrice et placez une deuxième fenêtre devant une partie de celle-ci. Laissez un bord de la Calculatrice visible.

1. Appuyez sur **Alt gauche + 4** sur la rangée supérieure du clavier. Relâchez les touches. L’aperçu du bureau se fige.
2. Placez la souris sur la partie visible de la Calculatrice. Le voile bleu indique la cible. Dans une zone de chevauchement, la fenêtre du dessus reste prioritaire.
3. Cliquez une fois. Dans un éditeur d’images, appuyez sur **Ctrl + V**. Si la Calculatrice fournit son rendu complet, vous retrouvez également la partie qui se trouvait derrière l’autre fenêtre.

**Confidentialité.** Vérifiez le résultat avant de le partager. Une zone masquée peut contenir des informations sensibles. Le pointeur et la teinte bleue restent exclus du résultat. Medusa ne crée aucun fichier de capture. Les fonctions d’historique ou de synchronisation du presse-papiers de Windows et les applications tierces peuvent conserver les images.

| Geste | Résultat |
| --- | --- |
| Alt gauche + 4 | Ouvrir ou relancer la sélection |
| Déplacer le pointeur | Changer de cible sans activer la fenêtre survolée |
| Clic gauche | Copier la fenêtre choisie |
| Échap ou clic droit | Annuler et conserver le contenu du presse-papiers |
| Attendre une minute | Fermer la sélection |
| Ctrl + V dans l’application de destination | Coller au format qu’elle prend en charge |

## Réglages

Cliquez sur l’œil. Sélectionnez **Français** ou **English**, puis **Suivre le système**, **Clair** ou **Sombre**. L’aperçu change dans la fenêtre. **Enregistrer** conserve les deux choix. **Annuler** ferme la fenêtre sans les appliquer.

Utilisez **Tab** ou **Maj + Tab** pour changer de contrôle, les flèches pour sélectionner une valeur et **Entrée** pour valider. **Échap** ferme d’abord la liste ouverte. Un clic droit sur l’œil donne accès aux réglages, à la version et à la commande **Quitter**.

## Qualité et limites

L’aperçu gèle le bureau pendant le choix. Les logiciels continuent de fonctionner. Au clic, Medusa demande à la fenêtre son rendu actuel via [PrintWindow](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-printwindow). Une vidéo peut donc avancer entre l’aperçu et la copie. Certaines fenêtres protégées ou accélérées par le GPU refusent la capture ou renvoient une image incomplète.

L’image garde ses dimensions en pixels. Une marge supplémentaire accueille l’ombre gaussienne. PNG et DIBV5 conservent la transparence. Le DIB classique utilise un fond blanc. La destination choisit son format.

## Dépannage

| Symptôme | Vérification |
| --- | --- |
| Aucune sélection | Vérifiez l’icône, utilisez Alt gauche et la touche 4 au-dessus des lettres. Si un autre utilitaire réserve déjà cette combinaison, libérez-la puis relancez Medusa. |
| La mauvaise fenêtre s’allume | Visez une partie visible de la fenêtre recherchée. Une fenêtre entièrement masquée ne peut pas être pointée. |
| Le collage montre une ancienne image | Recommencez sur une fenêtre simple, puis collez dans un éditeur d’images. La cible initiale peut refuser la capture ou le presse-papiers peut être occupé. |
| L’ombre apparaît sur du blanc | Essayez une destination qui accepte les images PNG transparentes. |
| La mise à jour ne démarre pas | Fermez les réglages, quittez Medusa depuis son menu, vérifiez le nom du fichier et relancez l’installateur. |

Pour signaler un problème, ouvrez une [issue](https://github.com/Spleeen/Medusa/issues) avec la version de Medusa, la version de Windows, la mise à l’échelle de chaque écran, l’application cible, les étapes, le résultat attendu et le résultat obtenu. Utilisez des données fictives et retirez les informations personnelles.

## Retour arrière et désinstallation

Après une mise à niveau depuis la version 1.2.1, fermez les réglages. Depuis le dossier qui contient l’installateur, exécutez sous PowerShell.

```powershell
Start-Process -FilePath '.\Medusa 1.3.0.exe' -ArgumentList '/restore' -Wait
```

Vérifiez la version dans les réglages. Le retour arrière nécessite la copie précédente dans le répertoire du programme. Sur une première installation, aucune version précédente de Medusa n’est disponible.

Pour désinstaller, quittez Medusa, retirez uniquement son raccourci de démarrage et le dossier du programme indiqué plus haut. Conservez le dossier des préférences pour une réinstallation.

## Développement

Utilisez Windows x64, PowerShell 7, Python 3, Rust stable avec Cargo, GCC et GNU windres de MSYS2 UCRT64. Installez la chaîne Rust compatible avec votre environnement GNU Windows. Vérifiez que ces outils figurent dans le PATH. Depuis la racine du dépôt, lancez les commandes suivantes.

```powershell
cd Sources
cargo fmt --check
.\package.ps1
```

Le script exécute les tests optimisés avec les versions de dépendances verrouillées dans [Cargo.lock](Sources/Cargo.lock). Il lance séparément les contrôles d’interface sur un bureau masqué et les copies sur une station privée. Une session Windows interactive reste nécessaire. Le script crée ensuite `Build\Medusa 1.3.0.exe`. Les fichiers de compilation sont temporaires. Le dossier Build est exclu de Git.

- [Sélection et capture](Sources/main.rs) - zones visibles, ordre des fenêtres et gestion du pointeur.
- [Composition](Sources/image.rs) - ombre, transparence, formats Windows et transfert de propriété au presse-papiers.
- [Préférences](Sources/settings.rs) et [ressources](Sources/windows.rc) - interface Win32.
- [Tests](Sources/Tests/checks.rs) - scénarios et mesures. Les lignes BENCH indiquent des microsecondes, après un essai d’échauffement, sur onze copies de chaque image synthétique. Elles excluent la sélection et la demande de rendu à l’application cible.

Le bureau de test peut utiliser un fond synthétique. Il ne valide ni le contenu protégé ni tous les pilotes graphiques. Complétez les contrôles sur un bureau réel avec deux fenêtres superposées, les quatre bords, le changement de cible rapide, l’annulation, le collage et la réouverture des préférences.

## Pourquoi Medusa ?

Dans le mythe grec, le regard de Méduse pétrifie. L’œil de Medusa fige le bureau juste le temps de choisir la fenêtre. Les quatre angles de l’icône rappellent le viseur.

## English quick start

Run `Medusa 1.3.0.exe` on Windows x64. Press **Left Alt + 4** on the number row, hover over a visible part of the window, click and paste with **Ctrl + V**. Press **Esc** or right-click to cancel. Click the tray icon, select **English** and choose **Save**. Review the pasted image before sharing. It can include content hidden behind other windows.

Nicolas Richard - Création le 26/12/2026 - Dernière modification le 01/01/2027
