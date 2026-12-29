[English](languages.md) · **Français**

# Langages et librairies

## Langages des jeux

| Langage | Exécution | État |
|---|---|---|
| TypeScript, JavaScript | types vérifiés puis effacés, code exécuté par QuickJS embarqué dans la cartouche | ✓ |
| Rust | compilé en WebAssembly | ✓ |
| C, C++ | compilés en WebAssembly | ◐ étape P9 |
| Lua, Python | interpréteur embarqué : Lua, MicroPython | ◐ étape P9 |
| Kotlin, Java | écartés | décision du 2026-12-28 |

### TypeScript

| Élément | Valeur | État |
|---|---|---|
| Fichiers | `game/src/main.ts`, qui exporte `init` et `update`, et ceux qu'il importe avec leur extension | ✓ |
| Fonctions | module `cart-sdk`, décrit dans `prototypes/p3-typescript/sdk/cart-sdk.d.ts` | ✓ |
| Mémoire | 12 Mo pour le jeu, 512 Ko de pile | ✓ |
| Syntaxe refusée | celle qui produit du code : `enum`, `namespace` | ✓ |
| Absents | DOM, `fetch`, minuteries, paquets npm | ✓ |
| Horloge et hasard de JavaScript | remplacés par ceux de la console, donc rejouables | ✓ |
| Erreurs | fichier, ligne et colonne du `.ts`, à la vérification comme à l'exécution | ✓ |

## Librairies partagées

Une librairie est un module WebAssembly copié dans la cartouche. Le même fichier sert à tous les langages, et une nouvelle
version ne change aucun ancien jeu.

| Élément | Valeur | État |
|---|---|---|
| Mémoire | la sienne, séparée de celle du jeu | ✓ |
| Fonctions | nombres seulement (32 bits entiers, 32 et 64 bits flottants), un résultat au plus | ✓ |
| Données | échangées par les images de la console, jamais par adresse | ✓ |
| Dessin | dans le plan image choisi par `draw_to` | ✓ |
| Accès | les fonctions de la console, mais pas une autre librairie | ✓ |
| Depuis Rust, C, C++ | importée directement, sous son nom | ✓ Rust |
| Depuis TypeScript | `import { draw } from "voxel"`, types vérifiés | ✓ |
| Copie dans la cartouche | automatique, si le jeu l'importe | ✓ |
| Livraison | `NOM.wasm`, et `NOM.d.ts` qui sert aussi de documentation | ✓ |

| Librairie | Rôle | Taille | État |
|---|---|---|---|
| `voxel` | paysage que l'on survole, d'après une carte de hauteurs de 256×256 : relief lissé, ou cubes de 2 à 16 cases (`blocks`) ; ni grotte ni surplomb. Objets en cubes (`drawModel`, `drawCube`), tournés dans tous les sens, cachés par le relief et les uns par les autres | 41 Ko | ✓ essai |
| 3D | triangles | | ◐ |

Les fonctions de `voxel` sont décrites dans `prototypes/p6-voxel/library/voxel.d.ts`.

## Fonctions du contrat

Un script ne peut pas importer une librairie lui-même, car son moteur est compilé d'avance. Il l'appelle par ces fonctions,
que l'outil d'assemblage cache derrière les vrais noms.

| Fonction | Rôle |
|---|---|
| `library_function(name, name_len)` | numéro d'une fonction, `"voxel.draw"` par exemple, ou -1 |
| `library_call(function, args, count)` | l'appelle avec des nombres de 64 bits, et rend son résultat |
