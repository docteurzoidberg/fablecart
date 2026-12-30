[English](cpu.md) · **Français**

# Processeur

Le « processeur » est une machine WebAssembly : la même cartouche tourne dans le navigateur et sans fenêtre, avec le même
résultat. Un assembleur propre à la console sera étudié plus tard (décision du 2026-12-28).

## Exécution

| Élément | Valeur | État |
|---|---|---|
| Langage machine | WebAssembly 2.0, entiers et flottants 32 et 64 bits, SIMD 128 bits | ✓ |
| Ajouts admis | appels terminaux, constantes étendues, exceptions | ✓ |
| Refusés | threads, SIMD relâché, GC, memory64, plusieurs mémoires | ✓ |
| Points d'entrée | `init` une fois, puis `update` à chaque image | ✓ |
| Rythme | 60 appels à `update` par seconde, soit 16,7 ms par image, console comprise | ✓ |
| Fréquence, cycles | aucune : la vitesse est celle de l'appareil du joueur. Le travail de chaque image est compté en points, sans rien limiter pour l'instant | ◐ |
| Budget conseillé par image | 20 millions de points, appelés une charge de 100 % ; valeur provisoire, voir plus bas | ◐ |
| Blocage | un appel qui dure plus de 2 secondes arrête la cartouche | ✓ |

Conséquence de l'absence de fréquence : un jeu trop lourd ralentit sur un petit appareil, et reste identique image par
image.

## Points

La console compte le travail du jeu, de ses bibliothèques, et le sien pour eux. Le total ne dépend que du jeu et des boutons : il est le même dans le
navigateur et sans fenêtre, sur toutes les machines (✓). Il dit à un agent que son jeu est trop lourd (✓), et donnera ensuite la même
vitesse à tous les joueurs (○).

| Élément | Valeur | État |
|---|---|---|
| Méthode | au chargement d'une cartouche, la console ajoute le compte à son code, une fois par suite d'instructions sans saut | ✓ |
| Unité | 1 point vaut environ une demi-nanoseconde sur un Raspberry Pi CM4, sans fenêtre | ◐ |
| Coût d'une instruction | 1 point ; 0 pour les constantes, les variables locales et les blocs | ◐ |
| Plus lourdes | lecture de la mémoire et sauts 2, flottants 3, appel 10, division et variable globale 12, appel par une table 14, saut par une table 16, racine carrée 26, appel de la console 80, agrandir la mémoire 2000 | ◐ |
| Copier ou remplir la mémoire | 8 points, puis 1 pour 2 octets | ◐ |
| Dessin | selon les pixels vraiment dessinés : sprite droit 1000 + 10 par pixel, tourné ou agrandi 1000 + 42 par pixel du cadre qui l'entoure, plan de tuiles 1,3 million, bitmap 0,3 million, plan avec `transform` ou `floor` 48 par pixel | ◐ |
| Son | 62 000 par voix qui joue, 45 000 pour l'écho | ◐ |
| Charge de 100 % | 20 millions de points dans une image, 10 ms sur le Raspberry Pi CM4 sans fenêtre. Le reste des 16,7 ms est pour le navigateur et l'image | ◐ |
| Exceptions | les fonctions qu'une exception quitte perdent leurs points, de la même façon partout | ✓ |

Ces coûts viennent de mesures sur un Raspberry Pi CM4. Sur trois jeux complets, le temps réel est entre 16 % sous le compte
et 32 % au-dessus, sans fenêtre et dans deux navigateurs (Firefox est le plus lent). Ils restent provisoires jusqu'à leur vérification fenêtre ouverte. Écarts connus : la mémoire lue dans le désordre
prend environ 8 fois plus de temps que compté, et jusqu'à 25 fois dans Firefox ; une petite boucle en TypeScript est sans doute comptée trop haut. Le compte n'est pas dans les états sauvegardés.
La table est dans `core/src/meter.rs` pour le code, et dans `core/src/work.rs` pour la console.

## Déterminisme

Mêmes boutons, mêmes images, partout. Le jeu n'a accès ni à l'heure ni au réseau ; le hasard vient de la console et part
toujours de la même valeur (✓). Exception à surveiller : les bits d'un NaN peuvent différer d'une machine à l'autre.

## Fonctions du contrat

Elles s'importent du module `console_v0` : la version est dans le nom, et une version inconnue est refusée.

| Fonction | Rôle |
|---|---|
| `frame()` | numéro de l'image, à partir de 0 |
| `random()` | 32 bits au hasard, toujours la même suite |
| `log(ptr, len)` | écrit un message pour le développeur, seulement avec `debug=yes` dans [cart.txt](cartridge.fr.md) |
| `fail(ptr, len)` | arrête la cartouche avec un message d'erreur |
