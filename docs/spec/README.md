# Fiches de référence de la console

Une fiche par partie importante. Le matériel est virtuel : tout est calculé par le cœur de la console (étude, D6). Les
fiches disent ce qu'est la console ; l'étude garde les raisons des choix, le journal garde les mesures.

| Fiche | Contenu |
|---|---|
| [video.md](video.md) | Puce graphique : écran, palette, images, plans, sprites |
| [sound.md](sound.md) | Puce son : voix, échantillons, musique, sortie |
| [cpu.md](cpu.md) | Processeur : exécution, rythme, instructions admises, déterminisme |
| [memory.md](memory.md) | RAM : mémoires du jeu, de la vidéo et du son, sauvegarde du joueur |
| [cartridge.md](cartridge.md) | ROM : format de la cartouche, fichiers embarqués, contrôles au chargement |
| [input.md](input.md) | Entrées : boutons, manettes, souris, clavier |
| [save-states.md](save-states.md) | États sauvegardés : revenir en arrière et rejouer |
| [languages.md](languages.md) | Langages des jeux et librairies partagées |
| [agent-tools.md](agent-tools.md) | Outils pour agents : lancer, voir, rembobiner |

## État de chaque ligne

| Marque | Sens |
|---|---|
| ✓ | construit dans les prototypes et testé |
| ◐ | décidé, pas encore construit ou pas encore appliqué |
| ○ | proposé, à confirmer par l'utilisateur ou par un essai |

Tout est en version 0 : une valeur peut encore changer jusqu'à la spécification v0 (étape P10).

## Tenue à jour

Un changement du cœur, du contrat ou d'une limite n'est fini que si la fiche est corrigée dans le même commit. Le
contrôle compare les fiches au code (fonctions du contrat, constantes, options de la console sans fenêtre) :

```bash
python3 tools/check_spec.py
```
