---
kind: study
status: done
created: 2027-01-01
updated: 2027-01-01
---
# Étude : Relecture du contrat avant le gel

> Étape P9 de `plan-prototypes.md`, point 2. Étude seulement : aucun changement du contrat avant les réponses de l'utilisateur.

## Contexte

`console_v0` a 68 fonctions. Après le gel, on peut en ajouter, jamais en changer une : mêmes images, mêmes sons, mêmes coûts (`PLAN.md`, 2026-12-30).

Lus en entier pour cette étude : les déclarations en TypeScript et en Rust, les fiches, le moteur des scripts, et dans le cœur tout ce qu'un jeu peut appeler. Un seul critère : **ce qu'on ne pourra plus corriger après**.
Un manque n'en est pas un, puisqu'on peut ajouter.

Ce que le gel ne touche pas :

- les mots de TypeScript et de Rust : ils sont copiés dans chaque jeu, seul le module `console_v0` est commun ;
- la librairie `voxel` et le moteur des scripts : chaque cartouche garde les siens ;
- les messages, les avertissements et les rapports.

## Contraintes

- Les onze jeux et démos publiés n'appellent ni `sprite`, ni `sprite_ex` (imports des fichiers du site, 2027-01-01). Aucun n'utilise L ou R.
- Les coûts réglés sur l'uConsole et la limite de 20 millions de points sont acceptés par l'utilisateur (V3, 2026-12-30) : à garder, sauf oubli.

## Constats

| N° | Constat | Preuve |
|---|---|---|
| 1 | **Le hasard est le même à chaque partie.** `random` part toujours de la même valeur, chez tous les joueurs | Rock Shooter lancé à l'image 60 puis à l'image 173 : mêmes rochers, presque aux mêmes places |
| 2 | **Une valeur impossible fait autre chose que demandé**, sans un mot : couleur 256 → 0, entrée 300 de la palette → 44, plan 9 → WINDOW, plan -1 → plan 0. TypeScript refuse déjà les plans faux, pas les couleurs | `set_color`, `clear`, `rect`, `text`, `plane`, `draw_to`, `show_map`, `sprite_full` dans le cœur |
| 3 | **Des réglages inconnus sont ignorés** : un jeu qui en donne un par erreur changerait d'aspect le jour où il prendrait un sens | retournements de `sprite_full` et `set_tile`, origine, partie de `mouse` |
| 4 | **Trois fonctions pour montrer un sprite, deux pour écrire.** `sprite` et `sprite_ex` ne servent à aucun jeu ; `text` sert à Voxel Strike | imports des jeux publiés |
| 5 | **Cinq fonctions ne comptent que l'appel**, 80 points, pour un vrai travail : voir « Mesures » | aucun `count` dans le cœur, et temps mesurés |
| 6 | Un sprite agrandi sans être tourné coûte autant qu'un sprite tourné | journal V4 : piste notée, pointes de Voxel Strike à 130 % |
| 7 | La profondeur des appels d'une fonction à elle-même n'est pas la même partout, et n'est écrite nulle part | limite de chaque moteur WebAssembly (déduit) |
| 8 | Un jeu avec `debug=yes` peut écrire des messages sans limite de taille, donc remplir la mémoire | `write_log` : rien ne borne le texte d'une image ; à traiter avec le maximum de mémoire |

## Mesures

200 appels par image pendant 240 images, sans fenêtre, sur l'ordinateur de développement, 2027-01-01. Les points sont **estimés** par comparaison avec `rect` et `read_image`, dont
le coût est connu. Les vrais coûts seront réglés sur l'uConsole.

| Fonction | Temps d'un appel | Points estimés | Points comptés |
|---|---|---|---|
| `resource_read`, 2 Mo | 44 µs | 1 700 000 | 80 |
| `load`, 64 Ko | 2,3 µs | 90 000 | 80 |
| `plane_tiles`, 256 × 256 | 1,1 µs | 45 000 | 80 |
| `plane_bitmap` | 0,7 µs | 28 000 | 80 |
| `play_music` | 0,5 µs | 20 000 | 80 |
| `set_color`, `scroll`, `stop_music` | moins de 0,05 µs | rien à ajouter | 80 |

## Options

| Constat | A | B |
|---|---|---|
| 1, hasard | un départ différent à chaque partie, écrit dans la partie enregistrée ; les essais gardent le départ fixe | rester comme aujourd'hui |
| 2 et 3, valeurs impossibles | ne rien faire, avec un avertissement à l'auteur | rester comme aujourd'hui |
| 4, doubles | retirer `sprite` et `sprite_ex` de `console_v0` ; en Rust, `sprite` s'écrit toujours pareil | tout garder |
| 5, coûts oubliés | compter le vrai travail | rester comme aujourd'hui |

## Recommandation

A partout. Un jeu en Rust qui appelle `sprite` ou `sprite_ex`, compilé avec la 0.2.0, devra être compilé de nouveau ; aucun des onze publiés n'est concerné.

## Questions

1. Hasard différent à chaque partie ? (recommandation : oui)
2. Valeur impossible : ne rien faire et prévenir l'auteur ? (recommandation : oui)
3. Retirer `sprite` et `sprite_ex` ? (recommandation : oui)
4. Compter le vrai travail des cinq fonctions ? (recommandation : oui)

## Hors périmètre

Ce qui peut s'ajouter après le gel : molette, écran tactile, cercles et lignes, flux de son libre, volume de la musique, boucle au milieu d'un échantillon, polices à largeur variable, triangles.

## Sources

Code du dépôt au commit `b7d98fa`, et fichiers des jeux du site le 2027-01-01.
