[English](input.md) · **Français**

# Entrées

| Élément | Valeur | État |
|---|---|---|
| Boutons | 8 : gauche 0, droite 1, haut 2, bas 3, A 4, B 5, START 6, SELECT 7 | ✓ 1 joueur |
| Clavier du joueur | flèches, X pour A, C pour B, Entrée pour START, Maj droite pour SELECT | ✓ |
| Lecture | une seule fois, au début de l'image : l'état ne change pas pendant `update` | ✓ |
| Manettes | croix et 8 boutons, 4 joueurs | ◐ |
| Souris et clavier lus par le jeu | prévus | ◐ |
| Tactile et sticks | plus tard | ◐ |

La croix compte ici parmi les 8 boutons. L'étude (D11) dit « croix + 8 boutons » : il manque donc 4 boutons, à ajouter
avec les manettes.

## Entrées programmées

Une règle par ligne, pour rejouer une partie sans joueur (✓). Les règles qui se chevauchent s'ajoutent :

```text
# première-dernière image, puis boutons ; un seul numéro pour une seule image
20-60 right
30-32 right+a
70 a
```

`console play` écrit les mêmes règles d'après ce que fait le joueur (✓) : sa partie se rejoue alors exactement, sans lui.

## Fonctions du contrat

| Fonction | Rôle |
|---|---|
| `button(button)` | 1 tant que le bouton est tenu |
| `button_pressed(button)` | 1 sur la seule image où il est enfoncé |
