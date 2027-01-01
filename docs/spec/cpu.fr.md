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
| Dessin | selon les pixels vraiment dessinés : sprite droit 1000 + 10 par pixel, tourné ou agrandi 1000 + 42 par pixel du cadre qui l'entoure, plan de tuiles 1,3 million, bitmap 0,3 million, plan avec `transform` ou `floor` 48 par pixel, `drawPixels` 2,5 par pixel, chargement d'une image 9 par pixel | ✓ |
| Son | 62 000 par voix qui joue, 45 000 pour l'écho | ✓ |
| Charge de 100 % | 20 millions de points dans une image, 10 ms sur le Raspberry Pi CM4 à pleine vitesse. Le reste des 16,7 ms est pour l'image, et pour un processeur qui ralentit afin d'économiser l'énergie | ✓ |
| Exceptions | les fonctions qu'une exception quitte perdent leurs points, de la même façon partout | ✓ |

Ces coûts viennent de mesures sur un Raspberry Pi CM4 (✓). Sur trois jeux complets, le temps réel est jusqu'à 24 % sous le compte, et sur les cinq scènes de
`demos/benchmark`, le jeu étalon, une charge pleine prend de 10 à 12 ms. Écarts connus : la mémoire lue dans le désordre au-delà de 128 Ko prend 3 à 9 fois plus de temps
que compté, et le compte ne peut pas le voir ; une petite boucle en TypeScript, les petits rectangles et les sprites droits sont comptés jusqu'à deux fois trop haut. Le compte de l'image en cours n'est pas dans les états sauvegardés.

Dans une fenêtre native sur le même ordinateur, sans aucun réglage, presque toutes les scènes montrent toutes leurs images jusqu'à une charge de 100 %, et les retards deviennent courants dès 115.
La cause est le plus souvent un processeur qui reste quelques secondes à sa vitesse la plus basse, un défaut de Linux avant 6.12.54 sur cette machine. Chromium est en retard plus tôt, dès 9 ms de travail environ.
Le PC qui sert à écrire la console peut faire 9 fois ce que la console autorise : un auteur n'y sent pas que son jeu est trop lourd, seule la charge le dit.
La table est dans `software/core/src/meter.rs` pour le code, et dans `software/core/src/work.rs` pour la console.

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

La règle est dans `software/core/src/pace.rs`. Dans les parties enregistrées, Small Time et Lantern Keep n'attendent jamais ; Voxel Strike attend 14 tours sur 15 800 images, dont 12 pendant un chargement.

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
