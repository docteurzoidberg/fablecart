[English](pictures.md) · **Français**

# Fichiers d'images

Planches, animations, polices, palettes, listes de couleurs et cartes, décrites par les fichiers du jeu : `load_sprites` les charge, puis
le jeu utilise des noms. Aucun code de découpage. Code : `prototypes/p2-abi/core/src/sprites_text.rs` et `pictures.rs` ; démo en deux
langages à partir des mêmes fichiers : `prototypes/p8-agent/pictures`.

## Le format

Un fichier dont le nom finit par `sprites.txt`, une ligne par chose. Un jeu peut en avoir plusieurs, par exemple un par niveau. `#` au
début d'un mot ouvre un commentaire.

```text
palette day    000000 1a1c2c f4f4f4 38b764
palette night  from=day 3=1f6f50
colors  red    0 1 2 12
colors  hurt   all=2

sheet hero       file=assets/sheets/hero.txt   size=16x16
anim  hero.walk  frames=0-3  speed=8
image hero.jump  frame=4
font  title      file=assets/sheets/title.png  size=8x8  chars="ABC!"

sheet world      file=assets/sheets/world.txt  size=16x16
tiles world      "#"=3 "="=4 "o"=7 "S"=.
map   level1     file=assets/maps/level1.txt   sheet=world
```

| Ligne | Effet | État |
|---|---|---|
| `palette` | couleurs des entrées 0, 1, 2… en RRVVBB, ou `NUMÉRO=COULEUR` ; `from=` part d'une autre palette ; plusieurs lignes de même nom se suivent | ✓ |
| `colors` | liste d'entrées de la palette : un pixel de valeur n montre le n-ième numéro ; `all=` donne le même à tous les pixels ; ce qui manque ne change pas, et la couleur 0 reste transparente | ✓ |
| `sheet` | un fichier découpé en images de même taille, numérotées à partir de 0, de gauche à droite puis de haut en bas | ✓ |
| `anim` | nommée `PLANCHE.NOM`, n'importe où dans le fichier de sa planche ; images à montrer, images par seconde (10 par défaut, 60 au plus), répétées sauf avec `loop=no` | ✓ |
| `image` | un nom pour une seule image, `PLANCHE.NOM`, pour les sprites et les tuiles | ✓ |
| `font` | images des caractères, dans l'ordre de `chars=`, toutes de même largeur | ✓ |
| `tiles` | image de chaque caractère, commune aux cartes d'une planche ; `.` pour une case vide ; plusieurs lignes de même nom se suivent | ✓ |
| `map` | un fichier texte, un caractère par tuile, sans commentaire ; tuiles de 8×8 ou 16×16 | ✓ |

- **Images en texte** : `.` est transparent, `0`-`9` puis `a`-`z` sont les couleurs 0 à 35. Les images se suivent, côte à côte ou de haut
  en bas (✓).
- **Images PNG** : converties à la construction du jeu. Une couleur prend le numéro qu'elle a dans les palettes, sinon une entrée
  libre, la même dans toutes les palettes. Au-delà de 256 couleurs, la construction s'arrête et nomme les fichiers (✓).
- Les chemins partent du dossier du jeu. `assets/sheets/` pour les dessins et `assets/maps/` pour les niveaux sont des habitudes, pas des règles.
- Tous les fichiers d'images sont vérifiés à la construction du jeu, chargés ou non, avec le fichier et la ligne de chaque erreur. Un
  nom ne sert qu'une fois par sorte dans un jeu. Un PNG qu'aucune ligne ne cite donne un avertissement (✓).

## Dans le jeu

| Élément | Valeur | État |
|---|---|---|
| Images d'une planche | parmi les 1024 images de la console, les derniers numéros libres ; une image vide n'en prend pas | ✓ |
| Caractères d'une police | dans la mémoire vidéo, mais ni parmi les images ni parmi les sprites | ✓ |
| Animation | calculée d'après le numéro de l'image et celui de son départ : rien de caché | ✓ |
| Origine d'un sprite | coin, milieu d'un côté, centre, ou n'importe quel point de l'image : elle reste en place quand l'image tourne, grandit ou se retourne | ✓ |
| Changement de palette | les 256 entrées sont remplacées ; celles que la palette ne donne pas reprennent leur couleur de départ | ✓ |
| Liste de couleurs | pour un sprite, ou pour un plan entier | ✓ |
| Lieux dessinés dans une carte | le jeu demande les cases d'un caractère : départ du joueur, ennemis, objets | ✓ |
| Polices à largeur variable | à la charge du jeu, une lettre à la fois | ○ |

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `load_sprites(name, len)`, `unload_sprites(name, len)` | charge un fichier d'images, ou le libère ; -1 s'il est faux, avec un message dans `last_error` |
| `sheet_image(name, len, index)` | numéro d'une image d'une planche, ou d'une ligne `anim` ou `image` ; -1 si elle est vide, -2 si elle n'existe pas |
| `animation_image(name, len, since)` | image à montrer pour une animation partie à l'image `since`, ou première image d'une planche ; mêmes réponses |
| `color_list(name, len)`, `font(name, len)` | numéro d'une liste de couleurs ou d'une police, pour les fonctions suivantes ; -1 si elle n'existe pas |
| `use_palette(name, len)` | remplace la palette |
| `show_map(plane, name, len)` | fait du plan une carte de tuiles ; rend ses colonnes dans les 16 bits du bas, ses lignes au-dessus |
| `map_cells(name, name_len, letter, ptr, len)` | écrit la colonne et la ligne, un octet chacune, des cases qui ont ce caractère ; rend leur nombre, ou -1 |
| `plane_colors(plane, colors)` | montre un plan avec une liste de couleurs, -1 pour ses propres couleurs |
| `sprite_full(image, x, y, flags, priority, angle, zoom, origin, origin_x, origin_y, colors)` | sprite avec une origine (0 aucune, 1 à 9 dans l'ordre de lecture depuis le coin en haut à gauche, 10 pour un point) et une liste de couleurs, ou -1 |
| `text_font(ptr, len, x, y, color, font)` | texte avec une police du jeu ; la couleur -1 garde celles des caractères |
