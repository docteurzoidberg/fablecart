# Puce son

**Rien n'est encore construit** : c'est l'étape P7. Cette fiche reprend la spécification de départ (étude, D12).

| Élément | Valeur | État |
|---|---|---|
| Sources | ondes simples et échantillons | ◐ |
| Musique | jouée par la console, depuis un fichier texte commun à tous les langages | ◐ |
| Synthèse FM, MP3 et OGG | plus tard | ◐ |
| Voix | 16, partagées entre musique et bruitages ; si tout est pris, la moins prioritaire est coupée | ○ |
| Ondes | carré à largeur réglable, triangle, dents de scie, sinus, bruit, onde dessinée | ○ |
| Réglages par voix | volume, panoramique, enveloppe, glissement de hauteur, vibrato, priorité | ○ |
| Échantillons | import WAV, bouclage, hauteur variable | ○ |
| Effet global | un écho, dosé voix par voix | ○ |
| Flux libre | le jeu ou une librairie envoie ses propres échantillons | ○ |
| Sortie | 48 kHz stéréo, soit 800 échantillons par image | ○ |
| Calcul | en entiers, identique partout, inclus dans les états sauvegardés | ○ |
| Latence visée | 33 à 50 ms, plus celle du navigateur *(calculé, à mesurer)* | ○ |
| Mémoire son | 2 Mo, séparée de la mémoire vidéo | ○ |

Pour les agents, qui n'entendent pas le résultat : export WAV et rapport lisible (notes, volume, saturation, silences,
voix coupées) (○).

## Fonctions du contrat

Aucune pour l'instant. Elles seront écrites en P7.
