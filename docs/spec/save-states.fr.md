[English](save-states.md) · **Français**

# États sauvegardés

Un état fige toute la console, pour revenir en arrière et rejouer. À ne pas confondre avec la sauvegarde du joueur
([memory.md](memory.fr.md)).

Code : `software/core/src/state.rs`.

| Élément | Valeur | État |
|---|---|---|
| Contenu | mémoire et variables WebAssembly du jeu et de chaque librairie, images, fichiers d'images chargés, plans, palette, sauvegarde du joueur, langue, boutons et ce que tiennent les joueurs, numéro d'image, travail dû et tours d'attente restants, hasard | ✓ |
| Son | sons et chansons chargés, échantillons, voix, position de la musique, écho | ✓ |
| Exactitude | rejouer les mêmes boutons redonne les mêmes images et le même son | ✓ |
| Échange | un état passe du navigateur à la console sans fenêtre, et inversement | ✓ |
| Pour le joueur | quatre places et une écrite quand il quitte, dans la [fenêtre](window.fr.md#menu-pendant-un-jeu) ; une page n'en garde aucun | ✓ |
| Validité | la cartouche exacte qui l'a créé : modifier le jeu invalide ses états | ✓ |
| Taille | 0,5 à 1,2 Mo pour nos jeux publiés, 240 Ko pour un petit jeu en Rust ; les pages vides ne sont pas écrites | ✓ |
| Durée sur PC | sauver 0,6 à 7 ms, restaurer 0,7 à 5 ms | ✓ |

## Format du fichier

Entiers petit-boutistes. Signature `FCS5`, empreinte de la cartouche, puis la console et le nombre de modules. Pour chaque
module, librairies d'abord : ses variables (64 bits chacune) et sa mémoire. Console et mémoires sont découpées en pages de 4 Ko, et seules les pages non vides sont écrites,
avec leur numéro. Un fichier abîmé ou d'une autre cartouche est refusé.

## Fonctions du contrat

Aucune : le jeu ne sait pas qu'on le fige.
