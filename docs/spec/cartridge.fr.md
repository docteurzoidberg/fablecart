[English](cartridge.md) · **Français**

# Cartouche

Un jeu est **un seul fichier `.wasm`** : le programme et ses fichiers (étude, D2).

| Élément | Valeur | État |
|---|---|---|
| Format | module WebAssembly standard | ✓ |
| Fichiers embarqués | une section personnalisée par fichier, nommée `res:CHEMIN` | ✓ |
| Fichiers ajoutés par `cart build` | les scripts `.ts`, et tous les `.txt` et `.wav` du dossier du jeu | ✓ |
| Taille | 8 Mo au plus | ◐ non appliquée |
| Doit exporter | `init`, `update` et `memory` | ✓ |
| Peut importer | les fonctions du module `console_v0` et celles de ses librairies | ✓ |
| Librairies partagées | une section personnalisée par librairie, nommée `lib:NOM`, voir [languages.md](languages.fr.md) | ✓ |
| Titre, auteur, icône | dans la cartouche | ○ |

Une cartouche ne dit rien de l'ordinateur qui l'a compilée : la commande `console` retire les chemins des sources (✓).

Ordre de grandeur : un jeu TypeScript pèse environ 730 Ko, presque tout étant le moteur QuickJS.

## Contrôles au chargement

La console vérifie chaque cartouche, et chacune de ses librairies, avant de les lancer et refuse, avec un message, un module qui (✓) :

- demande, librairies comprises, plus de 16 Mo de mémoire ;
- utilise une fonction WebAssembly refusée (voir [cpu.md](cpu.fr.md)) ;
- importe autre chose que des fonctions, ou une fonction inconnue de la console ;
- modifie une table, libère un segment, ou a une variable d'un type qu'un état ne peut pas garder ;
- exporte un nom réservé, qui commence par `__state_global_`.

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `resource_size(name, name_len)` | taille d'un fichier embarqué, ou -1 s'il n'existe pas |
| `resource_read(name, name_len, ptr, len)` | copie son début dans la mémoire du jeu ; rend le nombre d'octets, ou -1 |
