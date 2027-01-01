[English](cpu.md) · **Français**

# Processeur

Le « processeur » est une machine WebAssembly : la même cartouche tourne dans le navigateur, dans une fenêtre et sans elle, avec le même
résultat. Un assembleur propre à la console sera étudié plus tard (décision du 2026-12-28).

## Exécution

| Élément | Valeur | État |
|---|---|---|
| Langage machine | WebAssembly 2.0, entiers et flottants 32 et 64 bits, SIMD 128 bits | ✓ |
| Ajouts admis | appels terminaux, constantes étendues, exceptions | ✓ |
| Refusés | threads, SIMD relâché, GC, memory64, plusieurs mémoires | ✓ |
| Points d'entrée | `init` une fois, puis `update` à chaque image | ✓ |
| Rythme | 60 appels à `update` par seconde, soit 16,7 ms par image, console comprise ; 30 avec `fps=30` dans [cart.txt](cartridge.fr.md), avec deux fois plus de travail dans chacun | ✓ |
| Fréquence, cycles | pas d'horloge : le travail de chaque image est compté en points, et le même total est permis sur toutes les machines, voir plus bas | ✓ |
| Budget par image | 20 millions de points, appelés une charge de 100 %, voir plus bas | ✓ |
| Blocage | un appel dont le travail dépasse 2,4 milliards de points, soit deux secondes de la console, arrête la cartouche, au même endroit partout ; dix secondes pour `init`, qui calcule souvent des images. Pour ce que le compte voit mal, 10 secondes de temps réel | ✓ |

Un jeu trop lourd ralentit de la même façon sur un ordinateur rapide et sur un petit, et reste identique image par image.

## Points

La console compte le travail du jeu, de ses bibliothèques, et le sien pour eux. Le total ne dépend que du jeu et des boutons : il est le même dans le
navigateur et sans fenêtre, sur toutes les machines (✓). Il dit à un agent que son jeu est trop lourd (✓), et donne la même
vitesse à tous les joueurs (✓).

| Élément | Valeur | État |
|---|---|---|
| Méthode | au chargement d'une cartouche, la console ajoute le compte à son code, une fois par suite d'instructions sans saut | ✓ |
| Unité | 1 point vaut environ une demi-nanoseconde sur un Raspberry Pi CM4, sans fenêtre | ✓ |
| Coût d'une instruction | 1 point ; 0 pour les constantes, les variables locales et les blocs | ✓ |
| Plus lourdes | lecture de la mémoire et sauts 2, flottants 4, appel 10, division et variable globale 12, appel par une table 14, saut par une table 16, racine carrée 26, appel de la console 80, agrandir la mémoire 2000 | ✓ |
| Copier ou remplir la mémoire | 8 points, puis 1 pour 2 octets | ✓ |
| Dessin | selon les pixels vraiment dessinés : sprite droit 1000 + 10 par pixel, agrandi ou rétréci sans tourner 1000 + 12 par pixel du cadre qui l'entoure, tourné 1000 + 42, plan de tuiles 1,3 million, bitmap 0,3 million, plan avec `transform` ou `floor` 48 par pixel, `drawPixels` 2,5 par pixel, `read_image` 1,5 par pixel, chargement d'une image 9 par pixel, rectangle 300 + 55 par ligne, puis 3 pour 8 pixels, texte 640 par caractère, et environ 165 pour chacun de ses points | ✓ |
| Fichiers, sauvegarde, plans préparés | 1000, puis 1 par octet : `resource_read` et `load` par octet lu, `plane_tiles` 2 octets par case, `plane_bitmap` 76 800 ; `play_music` 3000 | ✓ |
| Son | 62 000 par voix qui joue, 45 000 pour l'écho | ✓ |
| Charge de 100 % | 20 millions de points dans une image, 10 ms sur le Raspberry Pi CM4 à pleine vitesse. Le reste des 16,7 ms est pour l'image, et pour un processeur qui ralentit afin d'économiser l'énergie | ✓ |
| Exceptions | les fonctions qu'une exception quitte perdent leurs points, de la même façon partout | ✓ |

Ces coûts viennent de mesures sur un Raspberry Pi CM4 (✓). Sur trois jeux complets, le temps réel est jusqu'à 24 % sous le compte, et sur les cinq scènes de
la démo Benchmark, le jeu étalon, une charge pleine prend de 10 à 12 ms. Écarts connus : la mémoire lue dans le désordre au-delà de 128 Ko prend 3 à 9 fois plus de temps
que compté, et le compte ne peut pas le voir ; une petite boucle en TypeScript, les petits rectangles et les sprites droits sont comptés jusqu'à deux fois trop haut. Le compte de l'image en cours n'est pas dans les états sauvegardés.

Dans une fenêtre native sur le même ordinateur, sans aucun réglage, presque toutes les scènes montrent toutes leurs images jusqu'à une charge de 100 %, et les retards deviennent courants dès 115.
La cause est le plus souvent un processeur qui reste quelques secondes à sa vitesse la plus basse, un défaut de Linux avant 6.12.54 sur cette machine. Chromium est en retard plus tôt, dès 9 ms de travail environ.
Le PC qui sert à écrire la console peut faire 9 fois ce que la console autorise : un auteur n'y sent pas que son jeu est trop lourd, seule la charge le dit.

Code : la table des coûts est dans `software/core/src/meter.rs` pour les jeux, et dans `software/core/src/work.rs` pour la console.

## Au-dessus de 100 %

Décisions du 2026-12-30. La console compte en tours, 60 par seconde. Une image dure un tour, ou deux à 30 images par seconde.

| Élément | Valeur | État |
|---|---|---|
| Report | le travail au-dessus de 100 % est dû ; les images plus légères le remboursent, mais n'économisent rien pour la suite | ✓ |
| Attente | chaque fois qu'un tour entier est dû, le jeu attend un tour de plus : l'image reste, `update` n'est pas appelé | ✓ |
| Exemple | toujours à 105 % : 57 images par seconde ; à 150 % : 40 ; une seule image à 180 % parmi des légères : aucune attente | ✓ |
| Son | la musique et les sons continuent à leur vitesse pendant l'attente | ✓ |
| Boutons | ce qui est appuyé pendant l'attente arrive à l'image suivante | ✓ |
| Chargement | le travail d'`init` n'est jamais dû : la première image commence aussitôt | ✓ |
| États sauvegardés | ce qui est dû et les tours restants en font partie | ✓ |
| Connu du jeu | non : ni sa charge, ni ses images par seconde. L'auteur les lit dans le rapport | ✓ |
| Machine plus lente que la référence | garde la vitesse, jusqu'à 4 tours d'un coup, et ne dessine pas les images que personne ne voit ; au-delà, le jeu y ralentit | ✓ |
| Moins d'images, pour la batterie | au choix du joueur, dans OPTIONS de la fenêtre (`FPS`, 60 ou 30) : le jeu garde sa vitesse. Le gain n'est pas encore mesuré | ✓ |

Code : `software/core/src/pace.rs`.

Dans les parties enregistrées, Small Time et Lantern Keep n'attendent jamais. Voxel Strike attend 12 tours sur 16 700 images dans une partie gagnée, tous pendant un chargement, et 60 sur 10 500 dans une partie perdue, la moitié à des moments chargés.

## Appels les uns dans les autres

Une fonction peut s'appeler elle-même, mais pas sans fin : la console arrête le jeu, et le dit (✓).

| Jeu | Profondeur | État |
|---|---|---|
| TypeScript | environ 770 appels d'une petite fonction, 240 à travers `map` ou `sort` ; moins avec beaucoup de variables. C'est la même partout, et l'erreur donne la ligne | ✓ |
| Rust et autres | 1000 appels marchent partout, avec quelques dizaines de variables chacun. Au-delà, cela dépend de l'ordinateur : une petite fonction a atteint 6000 appels dans Chromium, 33 000 sans fenêtre | ✓ |

Pour parcourir une grande carte ou une longue liste, une boucle avec sa propre liste de ce qui reste n'a pas cette limite.

## Déterminisme

Mêmes boutons, mêmes images, partout. Le jeu n'a accès ni à l'heure ni au réseau ; le hasard vient de la console (✓).
Chaque partie d'un joueur le fait partir d'une autre valeur, gardée dans l'enregistrement (`seed`) ; un jeu sans fenêtre part toujours de la même. Exception à surveiller : les bits d'un NaN peuvent différer d'une machine à l'autre.

## Fonctions du contrat

Elles s'importent du module `console_v0` : la version est dans le nom, et une version inconnue est refusée.

| Fonction | Rôle |
|---|---|
| `frame()` | numéro de l'image, à partir de 0 |
| `random()` | 32 bits au hasard, une autre suite à chaque partie |
| `log(ptr, len)` | écrit un message pour le développeur, seulement avec `debug=yes` dans [cart.txt](cartridge.fr.md) ; 64 Ko dans une image, le reste est perdu |
| `fail(ptr, len)` | arrête la cartouche avec un message d'erreur |
