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
| Fichiers | `main.ts`, qui exporte `init` et `update`, et ceux qu'il importe avec leur extension | ✓ |
| Fonctions | module `cart-sdk`, décrit dans `prototypes/p3-typescript/sdk/cart-sdk.d.ts` | ✓ |
| Mémoire | 12 Mo pour le jeu, 512 Ko de pile | ✓ |
| Syntaxe refusée | celle qui produit du code : `enum`, `namespace` | ✓ |
| Absents | DOM, `fetch`, minuteries, paquets npm | ✓ |
| Horloge et hasard de JavaScript | remplacés par ceux de la console, donc rejouables | ✓ |
| Erreurs | fichier, ligne et colonne du `.ts`, à la vérification comme à l'exécution | ✓ |

## Librairies partagées

| Élément | Valeur | État |
|---|---|---|
| Forme | module WebAssembly copié dans la cartouche, utilisable depuis tous les langages | ◐ étape P6 |
| Première | terrain voxel | ◐ étape P6 |
| Ensuite | 3D : triangles et petits objets voxel | ◐ |

## Fonctions du contrat

Aucune : chaque langage habille celles des autres fiches.
