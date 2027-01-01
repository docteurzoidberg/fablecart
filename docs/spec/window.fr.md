[English](window.md) · **Français**

# Fenêtre du joueur

Ce qu'ouvre `fablecart play` : la console telle que la voit un joueur, sans navigateur. Un jeu ne sait pas s'il tourne ici ou dans une page : il donne les mêmes images et les mêmes sons.

Code : `software/window` pour la fenêtre et le processus du jeu, `software/core/src/shell` pour les menus, que le cœur dessine et joue.

## Écran et son

| Élément | Valeur | État |
|---|---|---|
| Systèmes | Linux, Windows et Mac, sur processeurs PC et ARM. Là où aucune fenêtre ne peut s'ouvrir, le jeu est servi au navigateur | ✓ |
| Image | toujours à un agrandissement entier, au milieu, sans flou ; plus petite seulement dans une fenêtre minuscule | ✓ |
| Plein écran | F11 à tout moment, ou dans OPTIONS | ✓ |
| Rythme | celui de la [console](cpu.fr.md), quel que soit l'écran : 60, 59,9 ou 144 images par seconde | ✓ |
| Son | suit l'horloge de la carte son, en changeant sa vitesse de 0,5 % au plus | ✓ |
| Veille de l'écran | jamais pendant un jeu ; permise dans un menu que personne n'a touché depuis cinq minutes | ✓ |

## Menu de la console

Sans jeu dans le dossier, `fablecart play` montre une courte animation, puis ce menu. La croix déplace, A valide, B revient, et la souris le fait aussi.

| Ligne | Ce qu'elle fait | État |
|---|---|---|
| OPEN | les jeux du dossier, ou de tout le dépôt du joueur, et ceux pris sur le site, avec leur jaquette ; le dernier joué en premier ; 200 au plus | ✓ |
| ONLINE | les jeux du site, le plus récent en premier. A en télécharge un, compare son empreinte, puis le joue. Il reste dans OPEN, sans connexion | ✓ |
| OPTIONS | plein écran, volume, images par seconde (`FPS` : avec 30, le jeu garde sa vitesse), boutons (`CONTROLS`), langue des jeux, animation du démarrage (`BOOTSPLASH`) | ✓ |
| QUIT | ferme la fenêtre | ✓ |

CONTROLS donne la touche et le bouton de la manette pour chaque bouton de la console, et choisit ce qui ouvre le menu pendant un jeu : START et SELECT, ou SELECT seul, tenus une seconde, ou seulement Échap.
Échap marche toujours. Les touches elles-mêmes ne se changent pas.

## Menu pendant un jeu

Il s'ouvre avec Échap, avec les boutons ci-dessus, et quand une autre fenêtre passe devant. Le jeu s'arrête derrière lui sans le savoir : aucun temps ne passe pour lui.

| Ligne | Ce qu'elle fait | État |
|---|---|---|
| CONTINUE | revient au jeu ; B aussi | ✓ |
| SAVE | écrit un [état](save-states.fr.md) à l'une des quatre places ; demande avant d'en remplacer un autre | ✓ |
| LOAD | revient à l'un de ces quatre, ou à AUTO, que la console écrit quand le joueur quitte le jeu. Un état d'une autre version du jeu est montré, et refusé | ✓ |
| RESTART | recommence, après une question | ✓ |
| OPTIONS | les mêmes que plus haut | ✓ |
| MAIN MENU, ou QUIT | quitte le jeu : vers le menu s'il a été lancé de là, sinon la fenêtre se ferme | ✓ |

Quand un jeu s'arrête sur une erreur, la fenêtre reste et montre le message : n'importe quel bouton rejoue, Échap quitte. Où sont tous ces fichiers : [agent-tools.md](agent-tools.fr.md#installer-mettre-à-jour-retirer).

## Ce qui protège l'ordinateur

Une cartouche vient de n'importe qui. Deux choses la tiennent loin des fichiers du joueur.

1. C'est du WebAssembly : elle ne peut appeler que les [fonctions de la console](contract.fr.md), et aucune n'atteint un fichier ou le réseau.
2. Elle tourne dans un processus à elle, qui abandonne ses droits avant de lire le premier octet de la cartouche. Si WebAssembly lui-même avait une faille, ce qui en sortirait trouverait une pièce fermée. Les jaquettes y sont lues aussi.

| Système | Ce qui ferme le processus | État |
|---|---|---|
| Linux | Landlock pour les fichiers et les connexions, et une courte liste d'appels permis par seccomp. Sans Landlock, sur un Linux plus ancien, la liste seule les refuse | ✓ |
| Windows | un AppContainer sans aucun droit, qui ne peut pas lancer un autre programme. Il peut lire les fichiers de Windows que tout programme peut lire | ✓ |
| Mac | le bac à sable du système, qui refuse tout | ✓ |

- Un processus qui ne peut pas s'enfermer ne joue pas le jeu.
- La fenêtre ne fait confiance à rien de ce qui en vient : chaque réponse a une taille maximale, et celui qui reste muet 12 secondes, ou 90 à l'ouverture d'un jeu, est arrêté.
- Vérifié à chaque version par des programmes qui essaient d'ouvrir un fichier, une connexion ou un autre programme, sur les trois systèmes.

Dans une page, le navigateur fait le même travail avec son propre bac à sable.

## Fonctions du contrat

Aucune : un jeu ne peut pas savoir qu'il est dans une fenêtre.
