[English](play-with-the-console.md) · **Français**

# Jouer avec la console

Avec la console, les jeux s'ouvrent dans leur propre fenêtre, et ceux que tu as déjà marchent sans connexion. Il faut d'abord l'[installer](install.fr.md).

## Ouvrir la console

```bash
fablecart play
```

Si cette commande n'est pas connue, tape à sa place le chemin complet donné dans [Installer la console](install.fr.md#à-la-main).

<img src="../images/console-menu.png" alt="Le menu de la console : OPEN, ONLINE, OPTIONS, QUIT. À droite, la liste des jeux, avec la couverture de celui qui est choisi" width="100%">

Après une courte animation, son menu propose :

- **OPEN** : tes jeux, avec leur jaquette, le dernier joué en premier. Ce sont ceux du dossier où tu as tapé la commande, et ceux pris sur le site. Depuis `fablecart-studio`, tu vois tous les jeux que tu as faits ;
- **ONLINE** : les jeux du site. A télécharge celui que tu choisis et le lance. Il reste ensuite dans OPEN, même sans connexion ;
- **OPTIONS** : plein écran, volume, images par seconde (**FPS** : 30 économisent la batterie, le jeu garde sa vitesse), langue des jeux qui en ont plusieurs, animation du démarrage (**BOOTSPLASH**).
  **CONTROLS** montre chaque bouton au clavier et sur ta manette, et règle ceux qui ouvrent le menu en jeu ;
- **QUIT** : fermer la console.

Les boutons sont [les mêmes qu'en ligne](play-a-game.fr.md#les-boutons).

## Un fichier reçu d'un ami

Un jeu est une **cartouche** : un seul fichier `.wasm`, qui contient tout. Donne son nom à la commande :

```bash
fablecart play ~/Downloads/lantern-keep.wasm
```

C'est sans risque pour tes fichiers : une cartouche ne peut appeler que la console. Le README explique [comment tu es protégé](../../README.fr.md#jouer-au-jeu-de-quelquun-quon-ne-connaît-pas).

## Pendant le jeu

Échap, ou START et SELECT tenus une seconde, arrête le jeu et ouvre son **menu** : continuer, sauver la partie où tu en es (SAVE), la reprendre (LOAD), recommencer, changer les options, ou quitter.

<img src="../images/game-menu.png" alt="Un jeu, puis son menu ouvert par-dessus : CONTINUE, SAVE, LOAD, RESTART, OPTIONS, MAIN MENU" width="100%">

Quand tu quittes, la partie est aussi sauvée toute seule, sous le nom AUTO. Un jeu lancé depuis le menu de la console t'y ramène.

Ta progression est gardée avec la console, pas dans le navigateur : les deux ne se mélangent pas.

## Dans le navigateur

```bash
fablecart play ~/Downloads/lantern-keep.wasm --browser
```

La console affiche une adresse, `url` : ouvre-la dans ton navigateur. Le jeu n'est visible que depuis ton ordinateur. Ctrl+C dans le terminal arrête la console. C'est aussi ce qu'elle fait sur un
ordinateur qui ne peut pas ouvrir de fenêtre.

## Si ça ne marche pas

| Ce que tu vois | À essayer |
|---|---|
| « THE SITE DOES NOT ANSWER » | vérifie ta connexion, puis A pour recommencer. Les jeux déjà téléchargés sont dans OPEN |
| « THE GAME STOPPED » | le jeu a un défaut : une touche le relance, Échap le quitte. Envoie le message à son auteur |
| « not a cartridge » | ce fichier n'est pas un jeu, ou il est arrivé abîmé |
