[English](play-a-game.md) · **Français**

# Lancer un jeu

Un jeu Fablecart est une **cartouche** : un seul fichier `.wasm`, qui contient tout. Il se joue dans un navigateur, sans rien installer, ou dans une fenêtre de la console.

## Un jeu en ligne

Ouvre la [page des démos](https://docteurzoidberg.github.io/fablecart/) et clique sur un jeu. Il démarre tout de suite.

## Les boutons

La console a douze boutons. Chaque jeu dit à quoi il s'en sert ; sous l'image, la page rappelle les touches du clavier.

<img src="../images/buttons.fr.svg" alt="Clavier : flèches, X pour A, C pour B, S pour X, D pour Y, E pour L, R pour R, Entrée pour START, Maj droite pour SELECT. Manette : A à droite, B en bas, X en haut, Y à gauche, L et R sur les côtés." width="100%">

- **Manette** : branche-la, puis appuie sur un de ses boutons, sinon le navigateur ne la voit pas. Le stick gauche marche comme la croix. Les lettres écrites
  sur les boutons changent d'une marque à l'autre : un jeu récent te donne celles de ta manette, avec un plus ancien, fie-toi à la place des boutons.
- **À plusieurs** : s'il y a moins de manettes que de joueurs, le clavier est le joueur 1 et les manettes sont les suivants.
- **Souris** : certains jeux s'en servent. Si le jeu la capture, clique dans l'image pour commencer, et appuie sur Échap pour la récupérer : le jeu se met en pause.
- **Pause** : Échap, le bouton « Pause » sous l'image, ou START et SELECT tenus une seconde. Le jeu s'arrête aussi tout seul quand tu passes à une autre fenêtre. Une touche ou un clic le
  reprend, exactement où il en était.
- **Plein écran** : le bouton est sous l'image. Échap en sort, et met le jeu en pause.

## Ta progression

Si le jeu garde ta progression, elle reste **dans ce navigateur, sur cet ordinateur**. Une fenêtre privée l'oublie en se fermant, et effacer les données du site l'efface aussi.

## Un fichier reçu d'un ami

Il te faut la console : [installe-la](install.fr.md) d'abord. Ensuite :

```bash
fablecart play ~/Downloads/lantern-keep.wasm
```

Si cette commande n'est pas connue, tape à sa place le chemin complet donné dans [Installer la console](install.fr.md#linstaller).

- Le jeu s'ouvre dans sa **fenêtre**. Les boutons sont les mêmes. Échap, ou START et SELECT tenus une seconde, arrête le jeu et ouvre son **menu** : continuer, sauver la partie où tu en
  es (SAVE), la reprendre (LOAD), recommencer, ou quitter. Quand tu quittes, l'état AUTO est écrit tout seul. Ta progression est gardée avec la
  console, pas dans le navigateur : les deux ne se mélangent pas.
- **Sans nom de fichier**, `fablecart play` ouvre le menu de la console : la liste des jeux de ton dossier, avec leur jaquette, le dernier joué en premier. Quitter un jeu te ramène à la liste.
  **ONLINE**, au même endroit, montre les jeux du site : A télécharge celui que tu choisis et le lance. Il reste ensuite sur ton ordinateur, dans OPEN, même sans connexion.
  **OPTIONS**, aussi dans le menu en jeu, règle le plein écran, le volume, les images par seconde (**FPS** : 30 économisent la batterie, le jeu garde sa vitesse), la langue des jeux qui en ont plusieurs et l'animation du démarrage (**BOOTSPLASH**). **CONTROLS** montre chaque bouton au clavier et sur ta manette, et règle ceux qui ouvrent le menu en jeu.
- **Avec `--browser`** à la fin de la commande, ou sur un ordinateur qui ne peut pas ouvrir de fenêtre, elle affiche une adresse, `url` : ouvre-la dans ton navigateur. Le jeu n'est visible que depuis ton ordinateur. Ctrl+C dans
  le terminal arrête la console.

C'est sans risque pour tes fichiers : une cartouche ne peut appeler que la console. Le README explique [comment tu es protégé](../../README.fr.md#jouer-au-jeu-de-quelquun-quon-ne-connaît-pas).

## Si ça ne marche pas

| Ce que tu vois | À essayer |
|---|---|
| « THE SITE DOES NOT ANSWER » | vérifie ta connexion, puis A pour recommencer. Les jeux déjà téléchargés sont dans OPEN |
| « PAUSED » | le jeu attend : clique dans l'image ou appuie sur une touche |
| Pas de son | appuie sur une touche ou clique : les navigateurs attendent un geste avant de jouer un son |
| Les touches ne font rien | clique une fois dans la page : après avoir tapé une adresse, le clavier peut rester dans la barre du navigateur |
| La manette ne fait rien | appuie sur un de ses boutons, puis regarde sous l'image si elle est annoncée |
| « A file of this page could not be loaded » | recharge la page, ou coupe ton bloqueur de publicité pour ce site |
| « cartridge error » ou « timeout » | le jeu s'est arrêté : recharge la page, et envoie le message à son auteur |
| « THE GAME STOPPED », dans la fenêtre | la même chose : une touche relance le jeu, Échap le quitte |
| « not a cartridge » | ce fichier n'est pas un jeu, ou il est arrivé abîmé |
