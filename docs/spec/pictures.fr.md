[English](pictures.md) · **Français**

# Fichiers d'images

Planches, animations, polices, palettes, listes de couleurs, cartes et modèles en cubes, décrits par les fichiers du jeu : `load_sprites` les charge, puis
le jeu utilise des noms. Aucun code de découpage.

Code : `software/core/src/sprites_text.rs` et `pictures.rs` ; démo en deux langages à partir des mêmes fichiers : `software/tests/carts/pictures`.

## Le format

Un fichier dont le nom finit par `sprites.txt`, une ligne par chose. Un jeu peut en avoir plusieurs, par exemple un par niveau. `#` au
début d'un mot ouvre un commentaire.

```text
palette day    000000 1a1c2c f4f4f4 38b764
palette day    navy=65:16203a  red=80:shades(e83c3c)  88=shades(ffe048)
palette night  from=day tint=60688a 3=1f6f50
colors  red    0 1 2 12
colors  hurt   all=2

sheet hero       file=assets/sheets/hero.txt   size=16x16
anim  hero.walk  frames=0-3  speed=8
image hero.jump  frame=4
sheet hud        file=assets/sheets/hud.png
image hud.heart  at=0,0  size=7x6
font  title      file=assets/sheets/title.png  size=8x8  chars="ABC!"

sheet world      file=assets/sheets/world.txt  size=16x16
tiles world      "#"=3 "="=4 "o"=world.gem "S"=.
map   level1     file=assets/maps/level1.txt   sheet=world

materials ship   r=red y=88
model     drone  file=assets/models/drone.txt  size=9x5  materials=ship
model     gift   file=assets/models/gift.txt   size=7x7  materials=ship  view=front  depth=3
texture   red    top=blocks.brick  side=blocks.wall
```

| Ligne | Effet | État |
|---|---|---|
| `palette` | couleurs des entrées 0, 1, 2… en RRVVBB, ou `NUMÉRO=COULEUR` ; `from=` part d'une autre palette ; plusieurs lignes de même nom se suivent | ✓ |
| `palette`, couleurs nommées | `navy=65:16203a` : le nom désigne l'entrée 65 dans `colors`, `materials` et le code, et c'est la même entrée dans toutes les palettes | ✓ |
| `palette`, couleurs calculées | `80=shades(e83c3c)` : 8 nuances, de la plus sombre à la plus claire ; `tint=60688a` multiplie les couleurs venues de `from=` | ✓ |
| `colors` | liste d'entrées de la palette : un pixel de valeur n montre le n-ième numéro ; `all=` donne le même à tous les pixels ; ce qui manque ne change pas, et la couleur 0 reste transparente | ✓ |
| `sheet` | un fichier découpé en images de même taille, numérotées à partir de 0, de gauche à droite puis de haut en bas | ✓ |
| `sheet` sans `size=` | images de toutes tailles : chaque ligne `image` donne `at=` et `size=` dans un fichier PNG ; dans un fichier texte, une ligne vide ou un commentaire les sépare | ✓ |
| `anim` | nommée `PLANCHE.NOM`, n'importe où dans le fichier de sa planche ; images à montrer, images par seconde (10 par défaut, 60 au plus), répétées sauf avec `loop=no` | ✓ |
| `image` | un nom pour une seule image, `PLANCHE.NOM`, pour les sprites et les tuiles | ✓ |
| `font` | images des caractères, dans l'ordre de `chars=`, toutes de même largeur | ✓ |
| `tiles` | image de chaque caractère, par son numéro ou son nom, commune aux cartes d'une planche ; `.` pour une case vide ; plusieurs lignes de même nom se suivent | ✓ |
| `map` | un fichier texte, un caractère par tuile, sans commentaire ; tuiles de 8×8 ou 16×16 | ✓ |
| `materials` | pour chaque lettre des modèles, la première de ses 8 couleurs, de la plus sombre à la plus claire | ✓ |
| `model` | un objet en cubes : un fichier texte avec un dessin par couche, vue de dessus, de haut en bas, l'avant sur la première ligne ; avec `view=front depth=N`, un seul dessin de la face avant, épais de N cubes | ✓ |
| `texture` | porte le nom d'une couleur : deux images qui couvrent les cubes du sol de ses 8 couleurs dans la librairie `voxel` ; sans `side=`, le dessus est partout | ✓ |

- **Images en texte** : `.` est transparent, `0`-`9` puis `a`-`z` sont les couleurs 0 à 35. Les images se suivent, côte à côte ou de haut
  en bas (✓).
- **Images PNG** : converties à la construction du jeu. Une couleur prend le numéro qu'elle a dans les palettes, sinon une entrée
  libre, la même dans toutes les palettes. Au-delà de 256 couleurs, la construction s'arrête et nomme les fichiers (✓).
- Les chemins partent du dossier du jeu. `assets/sheets/` pour les dessins, `assets/maps/` pour les niveaux et `assets/models/` pour les modèles sont des habitudes, pas des règles.
- Tous les fichiers d'images sont vérifiés à la construction du jeu, chargés ou non, avec le fichier et la ligne de chaque erreur. Un
  nom ne sert qu'une fois par sorte dans un jeu. Un PNG qu'aucune ligne ne cite donne un avertissement, tout comme deux matières
  qui partagent des couleurs (✓).
- **Modèles** : 128 cubes par côté et 65 536 en tout, au plus. Une seule pose chacun : les modèles animés sont à étudier (✓).
- **Textures** : 15 à la fois, de 4×4, 8×8 ou 16×16 pixels par côté de cube. Un côté deux fois plus haut a un second dessin, pour les cubes sous le
  premier. Elles se dessinent telles qu'on les voit d'en haut, avec les 3 couleurs les plus claires de n'importe quelle matière : la librairie assombrit les
  côtés. Sans aucune texture, un paysage reste le même qu'avant (✓).
- **Limites** (✓) : 1 Mo de texte pour tous les fichiers d'images d'un jeu. Un seul ouvre 16 Mo au plus : les fichiers qu'il nomme, en pixels, les images de ses lignes `image` et
  les cubes de ses modèles. Les fichiers chargés ensemble décrivent 524 288 choses au plus : une pour chaque image d'une planche, vides comprises, chaque image d'une animation, caractère d'une police
  et caractère d'une carte, et 16 pour chaque ligne. Une carte a 256 colonnes et lignes au plus. Images, polices et modèles se partagent aussi les [4 Mo de mémoire vidéo](video.fr.md).
- Le fichier publié n'a aucun commentaire dans ces fichiers, et les compresse, voir [cartridge.md](cartridge.fr.md).

## Dans le jeu

| Élément | Valeur | État |
|---|---|---|
| Images d'une planche | parmi les 1024 images de la console, les derniers numéros libres ; une image vide n'en prend pas | ✓ |
| Caractères d'une police | dans la mémoire vidéo, mais ni parmi les images ni parmi les sprites | ✓ |
| Animation | calculée d'après le numéro de l'image et celui de son départ : rien de caché | ✓ |
| Origine d'un sprite | coin, milieu d'un côté, centre, ou n'importe quel point de l'image : elle reste en place quand l'image tourne, grandit ou se retourne ; le centre d'une taille impaire est le pixel du milieu, pour que des images de toutes tailles posées au même point bougent ensemble | ✓ |
| Changement de palette | les 256 entrées sont remplacées ; celles que la palette ne donne pas reprennent leur couleur de départ | ✓ |
| Mélange de deux palettes | n'importe quelle étape entre les deux, pour un fondu ou un coucher de soleil | ✓ |
| Liste de couleurs | pour un sprite, pour un texte, ou pour un plan entier | ✓ |
| Taille d'une image | donnée par son nom | ✓ |
| Texte | avec la police habituelle ou une police du jeu, agrandi de 1 à 16 fois, dans d'autres couleurs | ✓ |
| Modèles | montrés par la librairie `voxel`, voir [languages.md](languages.fr.md) ; le jeu peut lire leurs cubes | ✓ |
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
| `mix_palettes(from, from_len, to, to_len, part)` | la remplace par un mélange de deux autres : 0 est la première, 1 la seconde |
| `color(name, len)` | entrée d'une couleur nommée, ou -1 |
| `model(name, len)`, `materials(name, len)` | numéro d'un modèle ou d'une ligne `materials`, ou -1 |
| `model_size(model)` | ses cubes : de gauche à droite dans les 8 bits du bas, de l'avant vers l'arrière dans les 8 suivants, de haut en bas au-dessus ; 0 s'il n'existe pas |
| `read_model(model, materials, ptr, len)` | copie ses cubes, un octet chacun : couches depuis le haut, lignes depuis l'avant ; chacun est la première couleur de sa matière, 0 s'il est vide ; avec -1, ses propres matières ; rend leur nombre, ou -1 |
| `show_map(plane, name, len)` | fait du plan une carte de tuiles ; rend ses colonnes dans les 16 bits du bas, ses lignes au-dessus |
| `map_cells(name, name_len, letter, ptr, len)` | écrit la colonne et la ligne, un octet chacune, des cases qui ont ce caractère ; rend leur nombre, ou -1 |
| `plane_colors(plane, colors)` | montre un plan avec une liste de couleurs, -1 pour ses propres couleurs |
| `sprite_full(image, x, y, flags, priority, angle, zoom, origin, origin_x, origin_y, colors)` | montre une image ; `flags` : 1 la retourne horizontalement, 2 verticalement, 3 les deux ; une origine (0 aucune, 1 à 9 dans l'ordre de lecture depuis le coin en haut à gauche, 10 pour un point) et une liste de couleurs, ou -1 |
| `texture(index, part)` | les textures chargées, une par une, pour les librairies : première des 8 couleurs que l'une couvre (partie 0), numéro de l'image de son dessus (1), de ses côtés (2) ; -1 après la dernière |
| `text_full(ptr, len, x, y, color, font, zoom, colors)` | texte avec une police du jeu, ou l'habituelle avec -1, agrandi de 1 à 16 fois ; la couleur -1 garde celles des caractères, remplacées par une liste de couleurs ou non (-1) |
