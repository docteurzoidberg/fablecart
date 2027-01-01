[English](README.md) · **Français**

# Fiches de référence de la console

Une fiche par partie importante. Le matériel est virtuel : tout est calculé par le cœur de la console. Les
fiches disent ce qu'est la console aujourd'hui.

Code : les raisons des choix sont dans `plans/study-console-architecture.md`, les mesures dans `plans/journal.md`.

| Fiche | Contenu |
|---|---|
| [contract.md](contract.fr.md) | Version 0 du contrat : ce que garde un jeu publié, ce qui peut s'ajouter ou se corriger, ce qui n'est pas promis |
| [video.md](video.fr.md) | Puce graphique : écran, palette, images, plans, sprites |
| [pictures.md](pictures.fr.md) | Fichiers d'images : planches, animations, polices, palettes, listes de couleurs, cartes, modèles en cubes |
| [sound.md](sound.fr.md) | Puce son : voix, échantillons, musique, sortie |
| [cpu.md](cpu.fr.md) | Processeur : exécution, rythme, instructions admises, déterminisme |
| [memory.md](memory.fr.md) | RAM : mémoires du jeu, de la vidéo et du son, sauvegarde du joueur |
| [cartridge.md](cartridge.fr.md) | ROM : format de la cartouche, fichiers embarqués, contrôles au chargement |
| [input.md](input.fr.md) | Entrées : boutons, manettes, souris, clavier |
| [save-states.md](save-states.fr.md) | États sauvegardés : revenir en arrière et rejouer |
| [window.md](window.fr.md) | Fenêtre du joueur : écran, menus, ce qui protège l'ordinateur |
| [languages.md](languages.fr.md) | Langages des jeux et librairies partagées |
| [agent-tools.md](agent-tools.fr.md) | Outils pour agents : lancer, voir, rembobiner |

## État de chaque ligne

| Marque | Sens |
|---|---|
| ✓ | construit et testé |
| ◐ | décidé, pas encore construit ou pas encore appliqué |
| ○ | absent : laissé au jeu, ou seulement une idée |

Une valeur peut encore changer jusqu'à la version 1.0.0, la première publique. Ensuite, [contract.md](contract.fr.md) dit ce qui est gardé.

## Tenue à jour

Un changement du cœur, du contrat ou d'une limite n'est fini que si la fiche est corrigée dans le même commit, en anglais et en français. Le
contrôle compare les fiches au code (fonctions du contrat, constantes, options de la console sans fenêtre), et les deux
langues entre elles :

```bash
python3 tools/check_spec.py
```
