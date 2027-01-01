[English](input.md) · **Français**

# Entrées

| Élément | Valeur | État |
|---|---|---|
| Boutons | 12, ceux de la Super Nintendo : gauche 0, droite 1, haut 2, bas 3, A 4, B 5, START 6, SELECT 7, X 8, Y 9, L 10, R 11 | ✓ |
| Joueurs | 1 à 4, chacun ses boutons ; plus d'un s'annonce dans [cart.txt](cartridge.fr.md) | ✓ |
| Clavier du joueur 1 | flèches, X pour A, C pour B, S pour X, D pour Y, E pour L, R pour R, Entrée pour START, Maj droite pour SELECT | ✓ |
| Lecture | une seule fois, au début de l'image : l'état ne change pas pendant `update` | ✓ |
| Manettes | celles que trouve le navigateur ou la fenêtre, boutons aux mêmes places que sur la console ; le stick gauche sert aussi de croix | ✓ |
| Qui joue avec quoi | avec moins de manettes que de joueurs, le clavier est le joueur 1 et les manettes les suivants ; sinon la première manette est le joueur 1 | ✓ |
| Souris | pour le joueur 1, dans un jeu dont le [cart.txt](cartridge.fr.md) dit `mouse=yes` : sa place en pixels de la console, son mouvement, bouton gauche 12 et bouton droit 13 | ✓ |
| Bords | la place reste dans l'écran ; un mouvement commencé dans l'image avec un bouton tenu continue dehors | ✓ |
| Curseur | dessiné par la console au-dessus de tout : une flèche, ou une image ou animation choisie par le jeu ; il est dans les images des agents | ✓ |
| Souris tenue par le jeu | mouvement sans aucun bord et pas de curseur, pour regarder autour de soi à la première personne ; une page a besoin d'un clic du joueur, et Échap y met fin | ✓ |
| Clic plus court qu'une image | vu quand même par le jeu, pendant une image | ✓ |
| Pause | par le joueur, dans tous les jeux : Échap, START et SELECT tenus une seconde, ou le bouton de la page ; aussi quand la page perd le clavier, la souris qu'elle tenait ou le plein écran. Une touche, un clic ou un bouton de manette y met fin, et le jeu ne le voit pas. Le jeu ne sait rien de la pause, et une partie rejouée ne s'arrête jamais | ✓ |
| Menu pendant un jeu | dans la [fenêtre](window.fr.md#menu-pendant-un-jeu), la pause ouvre un menu : états, options, quitter. Le joueur y choisit les boutons qui l'ouvrent ; il s'ouvre aussi quand une autre fenêtre passe devant | ✓ |
| Page dans un site | `view=site` montre l'image seule, `lang=fr` choisit la langue des textes pour les joueurs ; décrit plus bas | ✓ |
| Nom des boutons | celui de ce que tient le joueur, pour un jeu qui l'écrit : clavier (`X`, `ENTER`, `R SHIFT`), Xbox (`B`, `MENU`), PlayStation (`CIRCLE`, `OPTIONS`), Nintendo (`A`, `+`), ou celui de la console. En anglais, 8 caractères au plus. Il suit ce qui est branché, même en cours de partie ; une manette passe avant le clavier. Les menus de la fenêtre les écrivent aussi, et OPTIONS, CONTROLS en donne la liste | ✓ |
| Manette inconnue | les noms de la Xbox quand elle a la disposition habituelle, ceux de la console sinon | ✓ |
| Molette, bouton du milieu, clavier lu par le jeu | plus tard | ◐ |
| Contrôles sur un écran tactile | à étudier : une manette dessinée à l'écran | ◐ |

## Entrées programmées

Une règle par ligne, pour rejouer une partie sans joueur (✓). Les règles qui se chevauchent s'ajoutent :

```text
# première-dernière image, puis boutons ; un seul numéro pour une seule image
20-60 right
30-32 right+a
70 a
90-120 right+2:left+2:a   # 2: est le joueur 2
```

Celles de la souris (✓). Elle reste où la dernière règle l'a mise :

```text
20 mouse 46,37
20-25 click
40-80 mouse 46,37 to 200,90   # en ligne droite
100-130 move 3,-1             # mouvement de chaque image, pour un jeu qui tient la souris
140-160 uncaptured            # le jeu demande la souris sans l'obtenir, comme après Échap
```

Ce que le joueur tient et lit, et d'où part le hasard (✓). Sans ces lignes, tout le monde a les noms de la console, la première langue du jeu et les mêmes nombres : un test donne les mêmes images sur tous les ordinateurs.

```text
language en-GB,fr             # dès le départ : les langues du joueur, la préférée d'abord
0 device keyboard             # jusqu'au prochain : gamepad, keyboard, xbox, playstation, playstation5 ou nintendo
300 device 2:xbox             # joueur 2
seed 12345                    # dès le départ : d'autres nombres au hasard, de 0 (ceux d'habitude) à 4294967295
```

Sans fenêtre, un jeu qui demande la souris l'obtient à l'image suivante, sauf pendant `uncaptured`.

`fablecart play` écrit les mêmes règles d'après ce que fait le joueur (✓) : sa partie se rejoue alors exactement, sans lui. Une
ligne `save BASE64` contient la sauvegarde qu'avait le joueur au départ.

## La page dans un site

Un site ouvre la page qui joue un jeu dans un cadre, depuis sa propre adresse. Ils se parlent alors par `postMessage`, et seulement avec la même origine (✓) :

| Message | De | Quand |
|---|---|---|
| `{ from: "fablecart", state: "started" }` | la page | après la première image du jeu, une fois |
| `{ from: "fablecart", state: "stopped", message }` | la page | le jeu s'est arrêté par une erreur, ou n'a pas pu démarrer ; 500 caractères au plus, une fois, et plus rien ensuite |
| `{ from: "fablecart-site", action: "pause" }` | le site | met le jeu en pause ; seul le joueur y met fin |

Avec `view=site`, une erreur n'est écrite dans la page que si le site n'a pas pu l'entendre. Un clic sur `#fullscreen` dans le cadre, pendant un clic du joueur, montre l'image en plein écran. La page marche sous une politique
de sécurité stricte : elle ne contient ni script ni style.

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `button(button)` | 1 tant que le bouton est tenu ; 16 de plus au numéro du bouton pour le joueur 2, 32 pour le joueur 3, 48 pour le joueur 4 |
| `button_pressed(button)` | 1 sur la seule image où il est enfoncé |
| `button_name(button, text, text_len)` | écrit le nom que le joueur lit sur ce bouton, numéros comme dans `button`, et renvoie sa longueur ; 14 est la croix entière, `ARROWS` ou `D-PAD` |
| `mouse(part)` | 0 : x, 1 : y, tous deux à -1 tant que la souris n'a pas bougé ; 2 et 3 : mouvement depuis l'image précédente ; 4 : 1 quand le jeu tient la souris |
| `capture_mouse(on)` | demande à tenir la souris, ou la rend avec 0 |
| `cursor(name, name_len, origin, origin_x, origin_y)` | une image ou une animation comme curseur, jusqu'au prochain changement ; `origin` comme dans `sprite_full` ; -1 quand le nom est inconnu |
| `show_cursor(shown)` | 0 cache le curseur, 1 redonne la flèche de la console |
