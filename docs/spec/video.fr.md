[English](video.md) · **Français**

# Puce graphique

Code : `software/core/src/lib.rs` et `planes.rs`.

## Écran et couleurs

| Élément | Valeur | État |
|---|---|---|
| Définition | 320×240, 60 images par seconde, ou 30 au choix de l'auteur | ✓ |
| Écran proche de 60 images par seconde (à 0,5 % près) | une image de jeu par image de l'écran, son compris : 59,9 donne un jeu 0,17 % plus lent, sans saut | ✓ |
| Pixel | 8 bits : un numéro de couleur | ✓ |
| Palette | 256 couleurs parmi 16,7 millions, une seule pour tout l'écran, modifiable à tout moment | ✓ |
| Palette de départ | RVB 3-3-2 | ✓ |
| Couleur 0 | transparente partout ; derrière tout, l'entrée 0 de la palette sert de fond | ✓ |
| Changement de palette en cours d'image | non prévu | ○ |

## Images

| Élément | Valeur | État |
|---|---|---|
| Nombre | 1024 images, communes aux sprites et aux tuiles | ✓ |
| Taille | de 1×1 à 256×256 | ✓ |
| Mémoire vidéo totale | 4 Mo pour toutes les images, polices et modèles : au-delà, le chargement est refusé | ✓ |

## Plans

```text
 devant   4 WINDOW : fixe, ne défile jamais (score, dialogues)
          3  \
          2   |  chacun : éteint, image ou carte de tuiles
          1   |  défilement, défilement par ligne, rotation et zoom, sol
          0  /
 fond     entrée 0 de la palette
```

| Élément | Valeur | État |
|---|---|---|
| Nombre | 4 plans qui défilent et 1 plan fixe | ✓ |
| Au démarrage | 0 et WINDOW en image, les autres éteints | ✓ |
| Plan image | 320×240, garde son contenu d'une image à l'autre, se répète sans fin | ✓ |
| Plan de tuiles | de 1 à 256 colonnes et lignes, tuiles de 8 ou 16 pixels, se répète sans fin | ✓ |
| Tuile | une image, retournable horizontalement et verticalement | ✓ |
| Défilement | horizontal et vertical, au pixel | ✓ |
| Défilement par ligne | un décalage horizontal pour chacune des 240 lignes, ajouté au défilement, gardé jusqu'au prochain changement ; sans effet tant que le plan est tourné ou couché en sol | ✓ |
| Rotation et zoom | tout plan qui défile, zoom de 1/64 à 64 | ✓ |
| Sol en perspective | tout plan qui défile, avec position, direction, hauteur de la caméra (1 à 1024 pixels de la carte) et ligne d'horizon | ✓ |

Angles : en degrés, dans le sens horaire. Pour un plan, l'angle est celui de la **caméra** (90 : la droite de la carte
est en haut). Pour un sprite, c'est l'image qui tourne.

Sol : un point situé à `d` pixels devant la caméra est à la ligne `horizon + hauteur × 160 / d`, à l'échelle `160 / d`.
Le jeu place lui-même ses sprites avec cette formule.

## Sprites

| Élément | Valeur | État |
|---|---|---|
| Nombre | 512 par image, les suivants sont ignorés ; pas de limite par ligne | ✓ |
| Durée | une image : le jeu les redemande à chaque `update` | ✓ |
| Priorité | le numéro du plan juste derrière le sprite, 3 par défaut | ✓ |
| Ordre | à priorité égale, le dernier demandé est devant | ✓ |
| Effets | retournements, rotation et zoom (64 au plus) autour du centre ou d'un autre point, autres couleurs | ✓ |
| Collisions | non fournies par la puce, à la charge du jeu | ○ |

## Dessin

`clear`, `rect` et `text` écrivent dans un plan image, choisi par `draw_to` ; chaque `update` commence sur le plan 0.
Sur un plan de tuiles ou éteint, ils ne font rien, et la console le signale une fois dans le journal. Police de 3×5 pixels,
une case de 4 pixels par caractère : majuscules, minuscules, accents d'Europe de l'Ouest, chiffres et ponctuation courante (✓). Le
texte est en UTF-8. Les accents prennent les 2 lignes au-dessus de `y`, les jambages la ligne sous la lettre. Un caractère absent de
la police montre un bloc plein, et la console le signale dans le journal. Un jeu peut apporter ses polices : voir
[pictures.md](pictures.fr.md).

## Valeurs qui n'existent pas

Une couleur hors de 0 à 255, un plan hors de 0 à 4, une ligne hors de l'écran, un retournement, une origine, une image, une liste de couleurs ou un bouton inconnus : l'appel ne fait rien, et un
avertissement nomme la fonction et la valeur, dans le rapport de `fablecart run` et dans la page de l'auteur (✓). Elle ne tient jamais lieu d'une autre valeur. Deux cas ne sont pas des erreurs : ce
qui est dessiné hors de l'écran, ou lu et écrit hors d'une carte, est ignoré sans un mot ; et une mesure trop grande, comme un zoom, une hauteur ou un volume, prend la valeur permise la plus proche.

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `set_color(index, rgb)` | change une couleur |
| `load_image(image, w, h, ptr, len)` | charge une image, un octet par pixel ; rend 0 si elle est refusée |
| `image_size(image)` | largeur dans les 16 bits du bas, hauteur au-dessus ; 0 si l'image n'existe pas |
| `read_image(image, ptr, len)` | recopie les pixels d'une image dans la mémoire du module ; rend leur nombre, ou -1 |
| `draw_pixels(x, y, w, h, ptr, len)` | copie un bloc de 320×240 au plus dans le plan choisi, couleur 0 comprise ; rend 0 s'il est refusé |
| `plane_off(plane)`, `plane_bitmap(plane)` | éteint un plan, ou en fait une image |
| `plane_tiles(plane, columns, rows, size)` | en fait une carte de tuiles ; rend 0 si elle est refusée |
| `set_map(plane, ptr, len)` | remplit la carte, 16 bits par case, -1 pour une case vide |
| `set_tile(plane, column, row, image, flags)`, `tile(plane, column, row)` | écrit ou lit une case |
| `scroll(plane, x, y)`, `scroll_line(plane, line, offset)` | montre le plan à partir de son pixel (x, y), et annule `transform` et `floor` ; ou décale une seule ligne |
| `transform(plane, x, y, angle, zoom)` | rotation et zoom, le point (x, y) au centre de l'écran |
| `floor(plane, x, y, angle, height, horizon)` | sol en perspective |
| `draw_to(plane)`, `clear(color)`, `rect(x, y, w, h, color)`, `text(ptr, len, x, y, color)` | dessin |

Les sprites s'affichent avec `sprite_full`, dans [pictures.md](pictures.fr.md). Les trois fonctions sur les pixels (`image_size`, `read_image`, `draw_pixels`) servent surtout aux librairies. Elles
existent en Rust ; en TypeScript, elles ne sont pas proposées, car trop lentes pixel par pixel (○).
