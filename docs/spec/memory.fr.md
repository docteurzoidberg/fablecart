[English](memory.md) · **Français**

# Mémoires vives

| Mémoire | Taille | Contenu | État |
|---|---|---|---|
| Jeu | 16 Mo au plus, par pages de 64 Ko, librairies comprises | variables, pile et tas du jeu, moteur du langage | ✓ |
| Vidéo | 4 Mo | images, polices et modèles | ✓ |
| Son | 2 Mo | échantillons | ✓ |
| Sauvegarde du joueur | 64 Ko | progression, scores, gardés entre deux parties | ✓ |

- La mémoire du jeu peut grandir jusqu'à 16 Mo, jamais rétrécir. Au-delà, l'agrandissement échoue (✓).
- Le jeu ne voit pas les mémoires vidéo et son : il y copie des données par les fonctions du contrat, 128 Ko au plus par
  appel, ou 8 Mo pour un fichier son (✓).
- Chaque librairie a sa propre mémoire, prise sur ces 16 Mo. Elle ne dépasse pas le maximum que la
  librairie déclare, et le jeu reçoit le reste (✓).
- Un jeu TypeScript dispose de 12 Mo sur les 16 : le reste sert au moteur (✓).

## Sauvegarde du joueur

Un seul bloc, que chaque `save` remplace. Un jeu TypeScript donne une valeur, gardée en JSON ; un jeu Rust donne un texte.

- Dans le navigateur, elle reste sur l'appareil du joueur, sous l'`id` de [cart.txt](cartridge.fr.md) : une nouvelle version du jeu la
  retrouve (✓).
- Dans la fenêtre, c'est un fichier gardé avec la console, dans `data/` (voir [agent-tools.fr.md](agent-tools.fr.md)) : ce n'est pas celle du navigateur (✓).
- Sans fenêtre, un jeu part sans sauvegarde, ou d'un fichier choisi ; une partie enregistrée contient la sauvegarde qu'avait le joueur (✓).
- Elle fait partie des états sauvegardés (✓).

Revenir en arrière est autre chose : voir [save-states.md](save-states.fr.md).

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `save(ptr, len)` | garde un bloc pour le joueur ; -1 s'il est trop long |
| `load(ptr, len)` | copie son début ; rend sa taille, ou -1 s'il n'y en a pas |
