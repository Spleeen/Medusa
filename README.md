# Medusa pour Windows

**Capturez une fenêtre sans la déplacer, même si une autre en recouvre une partie.** Une ombre transparente accompagne l’image copiée.

1. Appuyez sur **Alt gauche + 4**, avec le 4 au-dessus des lettres.
2. Survolez la partie visible de la fenêtre. La zone bleue indique votre sélection.
3. Cliquez, puis collez avec **Ctrl + V**. Pour annuler, appuyez sur **Échap** ou faites un clic droit.

| Pendant la sélection | Image copiée |
| :---: | :---: |
| <picture><source media="(prefers-color-scheme: dark)" srcset=".github/selection-dark.png"><img src=".github/selection-light.png" alt="Fenêtre des réglages sous le voile bleu de sélection de Medusa" width="510"></picture> | <picture><source media="(prefers-color-scheme: dark)" srcset=".github/capture-dark.png"><img src=".github/capture-light.png" alt="Réglages de Medusa avec une ombre transparente, sans voile bleu" width="510"></picture> |

*Medusa 1.3.0 sur un bureau de test. À gauche, aperçu du survol simulé. À droite, capture réelle des réglages.*

**Avant de partager**, vérifiez toute l’image. Une fenêtre peut révéler du contenu caché derrière une autre. Le pointeur et le voile bleu ne figurent pas dans la copie.

<details>
<summary><strong>Installer et configurer Medusa</strong></summary>

1. Utilisez `Medusa 1.3.0.exe` pour Windows x64. Conservez l’espace dans le nom du fichier, car il déclenche le mode installation. Vérifiez la provenance du fichier. Cette version ne porte pas de signature numérique.
2. Fermez la fenêtre des réglages si une version précédente fonctionne déjà. Lancez l’installateur avec votre compte Windows habituel.
3. Repérez l’œil dans la zone de notification, éventuellement sous la flèche des icônes masquées. Ouvrez les réglages pour vérifier la version. L’application démarre à l’ouverture de votre session.

| Élément | Emplacement |
| --- | --- |
| Programme | `%LOCALAPPDATA%\Programs\Medusa\Medusa.exe` |
| Préférences | `%LOCALAPPDATA%\Medusa\settings.dat` |
| Lancement automatique | `Win + R`, puis `shell:startup`, raccourci `Medusa.lnk` |

Cliquez sur l’œil. Sélectionnez **Français** ou **English**, puis **Suivre le système**, **Clair** ou **Sombre**. L’aperçu change dans la fenêtre. **Enregistrer** conserve les deux choix. **Annuler** ferme la fenêtre sans les appliquer.

Utilisez **Tab** ou **Maj + Tab** pour changer de contrôle, les flèches pour sélectionner une valeur et **Entrée** pour valider. **Échap** ferme d’abord la liste ouverte. Un clic droit sur l’œil donne accès aux réglages, à la version et à la commande **Quitter**.

</details>

<details>
<summary><strong>Qualité et dépannage</strong></summary>

L’aperçu gèle le bureau pendant le choix. Les logiciels continuent de fonctionner. Au clic, Medusa demande à la fenêtre son rendu actuel via [PrintWindow](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-printwindow). Une vidéo peut donc avancer entre l’aperçu et la copie. Certaines fenêtres protégées ou accélérées par le GPU refusent la capture ou renvoient une image incomplète.

L’image garde ses dimensions en pixels. Une marge supplémentaire accueille l’ombre gaussienne. PNG et DIBV5 conservent la transparence. Le DIB classique utilise un fond blanc. La destination choisit son format. La sélection se ferme automatiquement au bout d’une minute.

Medusa ne crée aucun fichier de capture. L’historique du presse-papiers et les applications de synchronisation peuvent conserver les images.

| Symptôme | Vérification |
| --- | --- |
| Aucune sélection | Vérifiez l’icône, utilisez Alt gauche et la touche 4 au-dessus des lettres. Si un autre utilitaire réserve déjà cette combinaison, libérez-la puis relancez Medusa. |
| La mauvaise fenêtre s’allume | Visez une partie visible de la fenêtre recherchée. Une fenêtre entièrement masquée ne peut pas être pointée. |
| Le collage montre une ancienne image | Recommencez sur une fenêtre simple, puis collez dans un éditeur d’images. La cible initiale peut refuser la capture ou le presse-papiers peut être occupé. |
| L’ombre apparaît sur du blanc | Essayez une destination qui accepte les images PNG transparentes. |
| La mise à jour ne démarre pas | Fermez les réglages, quittez Medusa depuis son menu, vérifiez le nom du fichier et relancez l’installateur. |

Pour signaler un problème, ouvrez une [issue](https://github.com/Spleeen/Medusa/issues) avec la version de Medusa, la version de Windows, la mise à l’échelle de chaque écran, l’application cible, les étapes, le résultat attendu et le résultat obtenu. Utilisez des données fictives et retirez les informations personnelles.

</details>

<details>
<summary><strong>Revenir à la version précédente ou désinstaller</strong></summary>

Après une mise à niveau depuis la version 1.2.1, fermez les réglages. Depuis le dossier qui contient l’installateur, exécutez sous PowerShell.

```powershell
Start-Process -FilePath '.\Medusa 1.3.0.exe' -ArgumentList '/restore' -Wait
```

Vérifiez la version dans les réglages. Le retour arrière nécessite la copie précédente dans le répertoire du programme. Sur une première installation, aucune version précédente de Medusa n’est disponible.

Pour désinstaller, quittez Medusa, retirez uniquement son raccourci de démarrage et le dossier du programme indiqué plus haut. Conservez le dossier des préférences pour une réinstallation.

</details>

<details>
<summary><strong>Compiler et tester à partir des sources</strong></summary>

Si vous disposez des sources, utilisez Windows x64, PowerShell 7, Python 3, Rust stable avec Cargo, GCC et GNU windres de MSYS2 UCRT64. Installez la chaîne Rust compatible avec votre environnement GNU Windows. Vérifiez que ces outils figurent dans le PATH. Depuis la racine du dépôt, lancez les commandes suivantes.

```powershell
cd Sources
cargo fmt --check
.\package.ps1
```

Le script exécute les tests optimisés avec les versions de dépendances verrouillées dans Cargo.lock (`Sources/Cargo.lock`). Il lance séparément les contrôles d’interface sur un bureau masqué et les copies sur une station privée. Une session Windows interactive reste nécessaire. Le script crée ensuite `Build\Medusa 1.3.0.exe`. Les fichiers de compilation sont temporaires. Le dossier Build est exclu de Git.

- Sélection et capture (`Sources/main.rs`) - zones visibles, ordre des fenêtres et gestion du pointeur.
- Composition (`Sources/image.rs`) - ombre, transparence, formats Windows et transfert de propriété au presse-papiers.
- Préférences (`Sources/settings.rs`) et ressources (`Sources/windows.rc`) - interface Win32.
- Tests (`Sources/Tests/checks.rs`) - scénarios et mesures. Les lignes BENCH indiquent des microsecondes, après un essai d’échauffement, sur onze copies de chaque image synthétique. Elles excluent la sélection et la demande de rendu à l’application cible.

Le bureau de test peut utiliser un fond synthétique. Il ne valide ni le contenu protégé ni tous les pilotes graphiques. Complétez les contrôles sur un bureau réel avec deux fenêtres superposées, les quatre bords, le changement de cible rapide, l’annulation, le collage et la réouverture des préférences.

</details>

<details>
<summary><strong>Pourquoi Medusa ?</strong></summary>

Dans le mythe grec, le regard de Méduse pétrifie. L’œil de Medusa fige le bureau juste le temps de choisir la fenêtre. Les quatre angles de l’icône rappellent le viseur.

</details>

## English

Press **Left Alt + 4**, hover over the window you want, click and paste with **Ctrl + V**. Press **Esc** to cancel. Check the image before sharing. It can reveal content hidden behind other windows. To change the language, click the eye in the notification area and choose **English**.

[Historique](CHANGELOG.md) / [Signaler un problème](https://github.com/Spleeen/Medusa/issues)
