---
name: console-game
description: Écrire, essayer ou corriger un jeu ou une démo pour la fantasy console, en TypeScript (ou en Rust) — structure, boucle écrire, vérifier, jouer sans fenêtre, regarder, rejouer, et pièges connus. À charger dès que l'utilisateur demande un jeu, une démo, un niveau, un effet graphique ou un essai qui tourne sur la console, même sans nommer le langage.
---

# Écrire un jeu pour la console

Ce skill est aussi le brouillon de la documentation des agents des joueurs (étape P8) : quand un jeu bute sur un manque
ou une surprise, le noter dans « Pièges ».

## Avant d'écrire

Lire `prototypes/p3-typescript/sdk/cart-sdk.d.ts` : toutes les fonctions y sont, en une page. Le détail et les limites sont
dans `docs/spec/video.md`. Exemples : `game/shooter` (petit jeu complet), `game/planes` (plans, rotation, sol, tuiles).

## Structure

Un dossier dans `prototypes/p3-typescript/game/`, avec un `main.ts` qui exporte `init` et `update` :

```ts
import { WINDOW, button, clear, drawTo, loadImage, sprite, text } from "cart-sdk";

let x = 150;

export function init(): void {
  loadImage(0, [".33.", "3333", "3333", ".33."]);
}

export function update(): void {
  if (button("right")) x += 2;
  clear(1);
  sprite(0, x, 118, { zoom: 2 });
  drawTo(WINDOW);
  clear(0);
  text("HELLO", 4, 4, 255);
}
```

`update` tourne 60 fois par seconde : il fait avancer le jeu, puis dessine. Les imports locaux portent leur extension
(`"./art.ts"`).

## Librairies

`import { draw } from "voxel"` suffit : l'outil ajoute la librairie à la cartouche. Elle est décrite dans
`prototypes/p6-voxel/library/voxel.d.ts`, et `prototypes/p6-voxel/game` montre le schéma habituel : ciel fixe sur le plan 0,
paysage sur le plan 1, sprites placés par `project`. Compiler avec `prototypes/p6-voxel/build.sh`, qui passe
`--libraries` ; `tools/try_game.sh` le passe aussi.

## Sons et musique

Un fichier `sounds.txt` dans le dossier du jeu, chargé par `loadSounds("sounds.txt")` dans `init`, puis `playMusic("theme")` et
`playSound("coin")`. Le format est décrit dans `cart-sdk.d.ts` ; modèles : `prototypes/p3-typescript/game/shooter/sounds.txt`
et `prototypes/p7-sound/game/sounds.txt`. Un agent n'entend pas : jouer avec `headless … --sound-report FICHIER`, puis lire les
lignes `WARNING` et vérifier que chaque son prévu apparaît à la bonne image.

- Un volume de musique entre 25 et 70 laisse de la place aux bruitages. Viser un niveau maximal de 40 à 80 %.
- Un son avec `length=hold` dure jusqu'à `stopSound` : garder son numéro.
- `playSound` à chaque image pour un moteur ou un vent épuise les voix : un seul son, puis `tuneSound`.
- Une musique qui boucle a des pistes dont la longueur divise la plus longue. Les barres `|` font vérifier chaque mesure.

## Boucle de travail

1. Écrire des entrées programmées qui traversent le jeu (`20-60 right+a`, une règle par ligne, numéros d'image).
2. `tools/try_game.sh DOSSIER SORTIE ENTRÉES IMAGE…` vérifie les types, joue et capture les images demandées.
3. **Regarder les PNG** : c'est là que se voient les couleurs, les superpositions et les textes coupés.
4. Pour un bug, `log(...)` écrit dans la sortie, et la même partie se rejoue à l'identique.
5. Un jeu gardé s'ajoute à `tests/check.mjs` (empreintes et états sauvegardés).

## Pièges

- **Couleur 0 : transparente**, dans les images comme dans les plans. Pour du noir opaque, prendre une autre entrée de la
  palette et la mettre à noir.
- **Un sprite ne dure qu'une image**, un plan garde son contenu. Donc `clear(0)` sur `WINDOW` avant de réécrire le score,
  mais inutile de redessiner un ciel fixe.
- Au départ, seuls les plans 0 et `WINDOW` sont des images : `clear`, `rect` et `text` ne font rien sur les autres.
- `planeTiles`, `planeBitmap` et `planeOff` effacent aussi le défilement et la rotation du plan.
- Une carte se répète sans fin, mais `getTile` rend -1 au dehors : ramener soi-même la position dans la carte.
- Police en majuscules, sans accents, 4 pixels par lettre : 80 caractères par ligne.
- Rotation et sol : l'angle d'un plan est celui de la caméra. Un sprite posé sur la carte prend donc l'angle opposé.
- Sprites sur un sol : `seenFrom` dans `game/planes/world.ts` et la formule de `docs/spec/video.md`.
- Pas de DOM, de `fetch`, de minuterie ni de paquet npm. `enum` et `namespace` sont refusés.
- Calculer les images dans `init`, pas à chaque `update`. Le temps par image se mesure avec `headless`.
