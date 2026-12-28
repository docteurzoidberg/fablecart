[English](memory.md) · **Français**

# Mémoires vives

| Mémoire | Taille | Contenu | État |
|---|---|---|---|
| Jeu | 16 Mo au plus, par pages de 64 Ko, librairies comprises | variables, pile et tas du jeu, moteur du langage | ✓ |
| Vidéo | 4 Mo | images, plans, palette | ◐ non appliquée |
| Son | 2 Mo | échantillons | ✓ |
| Sauvegarde du joueur | 64 Ko | progression, scores, gardés entre deux parties | ◐ rien de construit |

- La mémoire du jeu peut grandir jusqu'à 16 Mo, jamais rétrécir. Au-delà, l'agrandissement échoue (✓).
- Le jeu ne voit pas les mémoires vidéo et son : il y copie des données par les fonctions du contrat, 128 Ko au plus par
  appel, ou 8 Mo pour un fichier son (✓).
- Chaque librairie a sa propre mémoire, prise sur ces 16 Mo. Elle ne dépasse pas le maximum que la
  librairie déclare, et le jeu reçoit le reste (✓).
- Un jeu TypeScript dispose de 12 Mo sur les 16 : le reste sert au moteur (✓).

Revenir en arrière est autre chose : voir [save-states.md](save-states.fr.md).

## Fonctions du contrat

Aucune. La sauvegarde du joueur en demandera deux ou trois.
