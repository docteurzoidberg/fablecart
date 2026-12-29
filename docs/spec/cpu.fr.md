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
| Fréquence, cycles | aucune : la vitesse est celle de l'appareil du joueur | ◐ |
| Budget conseillé par image | à fixer après les mesures sur un Raspberry Pi CM4 et un téléphone (P10) | ○ |
| Blocage | un appel qui dure plus de 2 secondes arrête la cartouche | ✓ |

Conséquence de l'absence de fréquence : un jeu trop lourd ralentit sur un petit appareil, et reste identique image par
image.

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
