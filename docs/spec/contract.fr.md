[English](contract.md) · **Français**

# Version 0 du contrat

Ce sur quoi un jeu peut compter. **Un jeu garde pour toujours ce que lui donnait la console qui l'a fait : les mêmes images et les mêmes sons, pour le même travail, sur toutes les consoles suivantes.** Les autres fiches disent ce que fait chaque partie ;
celle-ci dit ce qui ne changera jamais pour un jeu publié, ce qu'une console suivante peut ajouter ou corriger, et ce qui n'est pas promis.

Elle prend effet avec la première version publique de Fablecart. D'ici là, tout peut encore changer.

## Ce que garde un jeu publié

| Partie | Ce qui est gardé | Détails |
|---|---|---|
| Fonctions | les 66 fonctions de `console_v0` listées plus bas : noms, nombres qu'elles prennent, résultats, effets | toutes les fiches |
| Valeurs fausses | ce qui ne fait rien continue à ne rien faire, et ne prend jamais un autre sens | [video.md](video.fr.md) |
| Images | 320×240, 256 couleurs, palette de départ, police habituelle, plans, sprites : chaque pixel, même quand quelque chose est tourné ou agrandi | [video.md](video.fr.md) |
| Sons | 16 voix, ondes, écho, musique : chaque échantillon | [sound.md](sound.fr.md) |
| Rythme | 60 ou 30 images par seconde, `init` une fois, puis `update` à chaque image | [cpu.md](cpu.fr.md) |
| Coûts | les points de chaque instruction et de chaque fonction, la charge de 100 %, les images qui attendent | [cpu.md](cpu.fr.md) |
| Limites vues par un jeu | mémoires, images, sprites, voix, échantillons, sauvegarde : ni plus petites ni plus grandes, car un jeu peut compter sur un refus | [memory.md](memory.fr.md) |
| Hasard | la même suite depuis le même départ | [cpu.md](cpu.fr.md) |
| Boutons et souris | leurs numéros, et le moment où ils sont lus | [input.md](input.fr.md) |
| Fichiers | la cartouche, sa fiche, `sprites.txt` et `sounds.txt` : chaque ligne acceptée garde son sens | [cartridge.md](cartridge.fr.md), [pictures.md](pictures.fr.md) |
| Programme | le WebAssembly accepté, les librairies partagées rangées dans un jeu | [cpu.md](cpu.fr.md), [languages.md](languages.fr.md) |
| Sauvegarde du joueur | toujours là, avec les mêmes octets, après une mise à jour de la console | [memory.md](memory.fr.md) |

Un nom retiré, `sprite` ou `sprite_ex`, n'est jamais réutilisé.

## Ce qu'une console suivante peut ajouter ou corriger

- De nouvelles fonctions dans `console_v0`, de nouvelles lignes ou options dans les fichiers d'un jeu, de nouvelles clés dans sa fiche, de nouvelles instructions.
- Un ajout change le numéro du milieu de la version, sauf une clé de la fiche que les anciennes consoles ignorent : un jeu fait avec la 0.4 peut demander une console 0.4. Une console plus ancienne le refuse avant qu'il démarre, et dit ce qui lui manque.
- Un ajout ne change rien pour les jeux qui ne s'en servent pas.
- Une erreur qu'un jeu peut voir peut être corrigée, et une limite agrandie, pour les jeux faits avec la nouvelle console. La console qui a fait un jeu est écrite dans son fichier (voir [cartridge.md](cartridge.fr.md)) : un jeu plus ancien
  garde l'ancien comportement, où qu'on y joue. Son auteur obtient le nouveau en le reconstruisant, puis il relance ses essais.
- Cela aussi change le numéro du milieu, jamais le dernier : de 0.3.0 à 0.3.1, un jeu ne voit aucune différence.
- Ces différences restent rares, car la console doit toutes les garder. Un grand changement va dans un autre module, `console_v1` : la console a alors les deux, et les jeux de `console_v0` marchent toujours.

## Ce qui n'est pas promis

| Partie | Ce qui peut changer |
|---|---|
| Textes pour les gens | messages d'erreur, avertissements, rapports, noms des boutons, menus, pause |
| Commandes | `fablecart`, ses options, la forme de ses rapports et des parties enregistrées |
| États sauvegardés | un état peut être refusé par une autre version de la console ; il est alors gardé, jamais effacé. La sauvegarde du joueur est autre chose |
| Mots de TypeScript et de Rust | les fichiers de `sdk/` sont copiés dans chaque jeu : un jeu garde les siens tant que son auteur ne les renouvelle pas |
| Moteur de TypeScript, librairie `voxel` | rangés dans chaque cartouche : un jeu publié garde celui qu'il a |
| Vitesse réelle | un ordinateur plus lent que la référence peut sauter des images, ou ralentir le jeu |
| Limites qu'aucun jeu ne voit | taille du fichier à publier, mémoire de la console dans une page, longueur des messages de `log` et de `watch` |

Deux choses ne sont pas les mêmes partout, et un jeu ne doit pas en dépendre : les bits d'un nombre qui n'en est pas un (NaN), et la profondeur des appels au-delà de ce que donne [cpu.md](cpu.fr.md).

## La seule exception

Une faille qui menace l'ordinateur d'un joueur est fermée aussitôt pour tous les jeux, même si l'un d'eux change. Les notes de la version le disent.

## Comment c'est vérifié

Chaque version rejoue une collection de jeux publiés, dans le navigateur et sans fenêtre. Un pixel, un échantillon ou un coût différent arrête la version (✓). Distinguer un jeu ancien d'un jeu récent n'est pas construit : rien n'en a encore besoin (◐).

Code : la collection est dans `software/tests/published/`, la liste des fonctions dans `software/core/src/contract.rs`.

## Les fonctions

Telles qu'une cartouche les importe : des nombres seulement. Un texte ou un bloc d'octets, ce sont deux nombres, son adresse dans la mémoire du jeu et sa longueur. Le nom de chaque nombre et son rôle sont dans la fiche de sa
partie. Un jeu en TypeScript ou en Rust se sert des fonctions plus simples de `sdk/`.

```text
animation_image(i32, i32, i32) -> i32
button(i32) -> i32
button_name(i32, i32, i32) -> i32
button_pressed(i32) -> i32
capture_mouse(i32)
clear(i32)
color(i32, i32) -> i32
color_list(i32, i32) -> i32
cursor(i32, i32, i32, i32, i32) -> i32
draw_pixels(i32, i32, i32, i32, i32, i32) -> i32
draw_to(i32)
fail(i32, i32)
floor(i32, f32, f32, f32, f32, i32)
font(i32, i32) -> i32
frame() -> i32
image_size(i32) -> i32
language(i32, i32) -> i32
last_error(i32, i32) -> i32
library_call(i32, i32, i32) -> f64
library_function(i32, i32) -> i32
load(i32, i32) -> i32
load_image(i32, i32, i32, i32, i32) -> i32
load_sample(i32, i32, i32, i32) -> i32
load_sounds(i32, i32) -> i32
load_sprites(i32, i32) -> i32
load_wav(i32, i32, i32) -> i32
log(i32, i32)
map_cells(i32, i32, i32, i32, i32) -> i32
materials(i32, i32) -> i32
mix_palettes(i32, i32, i32, i32, f32) -> i32
model(i32, i32) -> i32
model_size(i32) -> i32
mouse(i32) -> i32
plane_bitmap(i32)
plane_colors(i32, i32)
plane_off(i32)
plane_tiles(i32, i32, i32, i32) -> i32
play_music(i32, i32, i32) -> i32
play_sound(i32, i32, f32, i32, i32) -> i32
random() -> i32
read_image(i32, i32, i32) -> i32
read_model(i32, i32, i32, i32) -> i32
rect(i32, i32, i32, i32, i32)
resource_read(i32, i32, i32, i32) -> i32
resource_size(i32, i32) -> i32
save(i32, i32) -> i32
scroll(i32, i32, i32)
scroll_line(i32, i32, i32)
set_color(i32, i32)
set_map(i32, i32, i32) -> i32
set_tile(i32, i32, i32, i32, i32)
sheet_image(i32, i32, i32) -> i32
show_cursor(i32)
show_map(i32, i32, i32) -> i32
sprite_full(i32, i32, i32, i32, i32, f32, f32, i32, i32, i32, i32)
stop_music()
stop_sound(i32)
text(i32, i32, i32, i32, i32)
text_full(i32, i32, i32, i32, i32, i32, i32, i32)
texture(i32, i32) -> i32
tile(i32, i32, i32) -> i32
transform(i32, f32, f32, f32, f32)
tune_sound(i32, f32, i32, i32)
unload_sprites(i32, i32) -> i32
use_palette(i32, i32) -> i32
watch(i32, i32, f64)
```
