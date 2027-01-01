# Historique de Medusa

## 1.3.0 - 01/01/2027

### Performances

- Lecture des lignes de la fenêtre directement dans la surface capturée, sans copie intermédiaire de la zone recadrée.
- Préparation en parallèle du PNG et des formats Windows à partir de 262 144 pixels. Repli séquentiel si le second fil ne peut pas démarrer.
- Écriture des deux bitmaps directement dans la mémoire destinée au presse-papiers.
- Réutilisation de la région active quand le pointeur reste sur la même fenêtre.

### Réglages

- Aperçu de la langue et de l’apparence avant validation. Détection du thème des applications Windows.
- Contrôles natifs actualisés et version visible dans les réglages.
- Arrêt coopératif lors d’une mise à jour. Fermer les réglages avant de lancer celle-ci.

### Vérification

- Comparaison pixel par pixel du PNG et du DIBV5, y compris les marges, le recadrage et les lignes avec remplissage.
- Contrôles de navigation, d’enregistrement et d’annulation dans un profil de test.
- Mesures Full HD et 4K sur un presse-papiers privé.

## 1.2.1 - 01/01/2027

- Icône transparente avec un œil et quatre repères de cadrage.
- Détection des bandes que la fenêtre ne dessine pas. Conservation des véritables traits noirs.

## 1.2.0 - 28/12/2026

- Sélection sur bureau figé, priorité à la fenêtre visible au premier plan et copie avec ombre transparente.
