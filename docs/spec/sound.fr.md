[English](sound.md) · **Français**

# Puce son

Code : `software/core/src/sound.rs` et `sound_text.rs`. Raisons des choix : étude, D12.

| Élément | Valeur | État |
|---|---|---|
| Voix | 16 voix, partagées entre musique et bruitages | ✓ |
| Quand tout est pris | la voix la moins prioritaire est coupée, la plus ancienne d'abord ; musique : 3, bruitage : 5 sauf réglage de 0 à 9 | ✓ |
| Ondes | carré à largeur réglable, triangle, dents de scie, sinus, bruit, onde dessinée de 32 points | ✓ |
| Échantillons | 64 échantillons, en WAV de 8, 16 ou 24 bits ou calculés par le jeu ; ramenés à un canal ; bouclage du début à la fin | ✓ |
| Mémoire son | 2 Mo pour tous les échantillons, soit 21 s à 48 kHz | ✓ |
| Réglages d'un son | volume, panoramique, enveloppe, durée, glissement, vibrato, suite de notes, écho, priorité | ✓ |
| Effet global | un écho de 10 à 500 ms, dosé son par son | ✓ |
| Musique | jouée par la console, une chanson à la fois, en boucle ou une fois | ✓ |
| Sortie | 48 kHz stéréo, 16 bits, soit 800 échantillons par image | ✓ |
| Calcul | en entiers, identique partout, inclus dans les empreintes et dans les états sauvegardés | ✓ |
| Flux libre | le jeu ou une librairie envoie ses propres échantillons en continu | ○ |
| Reprise d'une boucle au milieu d'un échantillon | pour les sons tenus | ○ |
| Synthèse FM, MP3 et OGG | plus tard | ◐ |

Le volume suit l'oreille : 50 donne un quart du signal. Deux voix à plein volume atteignent la limite ; au-delà, le son
sature et le rapport le signale.

## Le fichier des sons

Un seul fichier texte, `sounds.txt`, pour tous les langages : les sons, puis les chansons. Une ligne par piste.

```text
echo delay=250 feedback=35 volume=50
sound lead wave=square duty=25 decay=80 echo=30
sound coin wave=square notes=B5,E6 step=70 length=300
sound snare sample=0

song theme tempo=132 beats=2
lead:  C4 - E4 . G4! - - - | A4 - - - G4 - - .
snare: . . . . x . . .     | . . . . x . . x
```

Un temps compte 4 pas et une mesure 4 temps, sauf `steps=` ou `beats=`. Un pas est une note, `x` pour la note habituelle du
son, `-` pour tenir, `.` pour le silence ; `!` joue plus fort. `lead#2:` est une deuxième piste du son `lead`. Une piste
courte se répète. Une faute donne sa ligne et les valeurs admises ; jouer un son
dont l'échantillon n'est pas chargé est aussi une erreur. Tous les réglages et leurs valeurs par défaut sont
dans le guide de chaque jeu, `AGENTS.md`.

## Dans la fenêtre et dans le navigateur

Une courte file d'attente absorbe l'écart entre l'écran et la carte son, dans les deux. La [fenêtre](window.fr.md) joue tout de suite, et le joueur règle son volume dans OPTIONS.

Dans une page, le Worker envoie le son de chaque image à un `AudioWorklet`, sans `SharedArrayBuffer`. La file a deux images ;
elle s'allonge si des images arrivent en retard. La vitesse varie de 0,5 % au
plus pour la garder stable. Le navigateur reste muet jusqu'à la première touche.

Attente mesurée dans Chromium sans écran : 34 ms, à laquelle le navigateur ajoute la sienne. La page l'affiche sous le jeu, sauf dans un site.

## Pour un agent, qui n'entend pas

`fablecart run FILE.wasm … --sound-report FICHIER` écrit un texte : niveau, voix occupées, saturation, voix coupées, sons non joués, silences,
puis chaque note et chaque bruitage avec son numéro d'image. `--wav FICHIER` écrit le son (✓).

## Fonctions du contrat

Celles qui échouent rendent -1, et `last_error` dit pourquoi. Une note est en demi-tons : 60 est C4.

| Fonction | Rôle |
|---|---|
| `load_sounds(text, len)` | remplace tous les sons et toutes les chansons ; ce qui jouait s'arrête |
| `load_wav(sample, ptr, len)` | lit un fichier WAV, 8 Mo au plus |
| `load_sample(sample, rate, ptr, len)` | échantillon calculé, valeurs de 16 bits, `rate` par seconde : 1000 à 48 000 |
| `play_sound(name, len, note, volume, pan)` | joue un son ; rend son numéro, ou 0 si toutes les voix étaient plus importantes ; note négative : celle du son |
| `tune_sound(sound, note, volume, pan)` | le change pendant qu'il joue ; note ou volume négatif, ou panoramique sous -100 : inchangé |
| `stop_sound(sound)` | l'arrête avec son relâchement ; sans effet s'il est fini |
| `play_music(name, len, looped)` | remplace la chanson en cours |
| `stop_music()` | l'arrête |
| `last_error(ptr, len)` | copie le message de la dernière fonction qui a échoué, pour les sons et les images ; rend sa longueur |
