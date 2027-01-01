[English](cartridge.md) · **Français**

# Cartouche

Un jeu est **un seul fichier `.wasm`** : le programme et ses fichiers.

| Élément | Valeur | État |
|---|---|---|
| Format | module WebAssembly standard | ✓ |
| Fichiers embarqués | une section personnalisée par fichier, nommée `res:CHEMIN` | ✓ |
| Fichiers ajoutés par `fablecart build` | les scripts `.ts`, et tous les `.txt` et `.wav` du dossier du jeu | ✓ |
| Images | les fichiers que cite `sprites.txt`, dans tous les langages ; les PNG déjà convertis, voir [pictures.md](pictures.fr.md) | ✓ |
| Taille | 8 Mo au plus (8 388 608 octets) pour le fichier à publier : `fablecart build` refuse au-delà | ✓ |
| Doit exporter | `init`, `update` et `memory` | ✓ |
| Peut importer | les fonctions du module `console_v0` et celles de ses librairies | ✓ |
| Librairies partagées | une section personnalisée par librairie, nommée `lib:NOM`, voir [languages.md](languages.fr.md) | ✓ |
| Fiche du jeu | `cart.txt`, voir plus bas | ✓ |
| Version | celle de la console qui l'a faite, `res:*console` : dite quand une autre version ne sait pas jouer la cartouche | ✓ |

Une cartouche ne dit rien de l'ordinateur qui l'a compilée : la commande `fablecart` retire les chemins des sources (✓).

Ordre de grandeur : un jeu TypeScript pèse environ 1,1 Mo, presque tout étant le moteur QuickJS, compilé pour la vitesse plutôt que pour la taille (décision du 2026-12-30 :
330 Ko de plus, 15 % de travail en moins à chaque image).

## La fiche du jeu

`game/cart.txt`, une `clé=valeur` par ligne :

| Clé | Valeur | État |
|---|---|---|
| `id` | tiré au hasard, donné par `fablecart new`, ou par `fablecart build` s'il manque ; la sauvegarde du joueur lui appartient | ✓ |
| `title`, `author` | montrés par la page | ✓ |
| `description.fr`, `description.en`… | une phrase courte par langue, 160 caractères au plus : ce que fait le joueur ; pour les sites, les liens partagés et les menus. Un lecteur voit sa langue, ou la première ligne écrite : celle de l'auteur. Aucune langue n'est celle par défaut. `description` seule, sans langue, est toujours lue | ✓ |
| `languages` | celles des textes du jeu, comme `fr,en` ; la première pour un joueur qui n'en lit aucune. Titre et jaquette sont les mêmes dans toutes. Voir [languages.md](languages.fr.md) | ✓ |
| `players` | 1 à 4, pour les manettes | ✓ |
| `fps` | images par seconde : `60`, la valeur habituelle, ou `30`, avec deux fois plus de travail dans chacune, voir [cpu.md](cpu.fr.md) | ✓ |
| `mouse` | `yes` quand le jeu lit la souris, `no` sinon et quand la ligne manque | ✓ |
| `debug` | `yes` pendant que l'auteur cherche une erreur : les messages de `log` sont écrits. `no` sinon et quand la ligne manque : rien n'en sort de la console | ✓ |
| `icon` | une image du jeu, `PLANCHE`, `PLANCHE:NUMÉRO` ou `PLANCHE.NOM`, ou un fichier PNG de 256×256 au plus | ✓ |
| `cover` | un fichier PNG de 320×240, pour la page du jeu ; fait à la demande, jamais tout seul | ✓ |
| `source` | `hidden`, valeur habituelle, ou `open` : voir plus bas | ✓ |
| `category` | `game`, valeur habituelle, ou `demo` pour ce qui montre une capacité de la console ; pour ranger les jeux d'un site. Une autre valeur est refusée par `fablecart build`, et compte comme `game` chez un joueur | ✓ |

`fablecart build` refuse une clé inconnue. Une console qui joue une cartouche l'ignore : une version plus récente a pu l'écrire.

Le numéro de version dit si une cartouche faite par une console plus récente peut marcher. Le dernier numéro, comme dans 0.2.1, ne change rien pour les jeux, ni fonction de `console_v0`, ni format, ni ce qu'ils montrent ; une nouveauté ou une correction change celui du milieu : la 0.2.0 a ajouté les noms des boutons et les langues, la 0.3.0 a retiré deux anciennes fonctions et compte le travail des fichiers et des sauvegardes. Voir [contract.md](contract.fr.md). Une clé de plus dans `cart.txt` n'en est pas une : les consoles plus anciennes l'ignorent.

Les deux images sont réécrites en entrant dans la cartouche : ce qu'un logiciel de dessin dit de son auteur ne sort pas.

## Le fichier à publier

`fablecart build` fait `dist/TITRE.wasm` : c'est le seul fichier à envoyer. Les essais en utilisent un autre, `out/game.wasm`, dont les erreurs donnent leur ligne.

| `source` | Un jeu TypeScript contient | État |
|---|---|---|
| `hidden` | des scripts compilés pour son moteur (bytecode QuickJS), sans commentaires ni numéros de ligne | ✓ |
| `open` | son TypeScript, lisible par tous | ✓ |

Dans tout jeu publié, dans les deux langages (✓) :

- les commentaires de `sprites.txt`, des dessins, de `sounds.txt` et de `cart.txt` sont retirés ;
- `sprites.txt`, dessins, cartes, modèles et fichiers PNG convertis sont compressés (deflate, 64 Mo au plus une fois ouverts) : illisibles au premier regard. Les sons et `cart.txt`
  restent du texte, et un site peut lire `cart.txt` sans la console.

Tout cela rend la copie difficile, pas impossible. Un jeu Rust est toujours compilé.

Rien dans une cartouche ne prouve que son auteur est bien celui qu'il dit : c'est le rôle du site, où chacun publie avec son compte.

## Contrôles au chargement

La console vérifie chaque cartouche, et chacune de ses librairies, avant de les lancer et refuse, avec un message, un module qui (✓) :

- demande, librairies comprises, plus de 16 Mo de mémoire ;
- utilise une fonction WebAssembly refusée (voir [cpu.md](cpu.fr.md)) ;
- importe autre chose que des fonctions, ou une fonction que ni la console ni une de ses librairies ne donne, ou une fonction de la console avec d'autres nombres ;
- modifie une table, libère un segment, ou a une variable d'un type qu'un état ne peut pas garder ;
- exporte un nom réservé, qui commence par `__state_global_`.

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `resource_size(name, name_len)` | taille d'un fichier embarqué, ou -1 s'il n'existe pas |
| `resource_read(name, name_len, ptr, len)` | copie son début dans la mémoire du jeu ; rend le nombre d'octets, ou -1 |
