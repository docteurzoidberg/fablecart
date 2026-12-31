---
kind: study
status: done
created: 2026-12-30
updated: 2026-12-30
---
# Étude : Runtime native : jouer et créer sans navigateur

> Étude seulement : aucun code, aucune modification du projet en dehors de ce fichier et du plan `plan-desktop-app.md`.

## Contexte

Étape D0 de `plan-desktop-app.md`, avancée avant P9 à la demande de l'utilisateur (2026-12-30). Le navigateur reste la première façon de jouer.

Ce qui existe déjà :

- **Un essai jetable**, `prototypes/p11-window` : 842 lignes de Rust autour du cœur, avec la bibliothèque SDL pour la fenêtre, le son et les manettes. Un seul fichier de 6 Mo (ARM) ou 9 Mo (x86), qui utilise le SDL2 de la machine.
- **Des mesures sur l'uConsole** (journal, V2b) : Small Time montrait 2834 images sur 3000 dans cette fenêtre, contre 919 dans Chromium et 1180 dans Firefox. Depuis V4, les trois jeux en
  montrent 2997.
- **Le cœur sait déjà** figer et reprendre une partie (`docs/spec/save-states.md`), rejouer une partie enregistrée à l'identique, et lire titre, icône et jaquette d'une cartouche.
- **Les fichiers d'un jeu sont du texte** : planches (`hero.txt`), cartes, `sprites.txt`, `sounds.txt`. Seules certaines planches sont des PNG.

Ce qui manque : menus, isolement du jeu, souris, choix d'un jeu, réglages, outils, Windows.

## Contraintes

Demandes et réponses de l'utilisateur (2026-12-29 et 2026-12-30), détaillées dans les Décisions du plan :

- Linux (PC et ARM) d'abord, puis Windows ; Mac s'il y a de quoi l'essayer. Un seul programme Linux ARM, rien de propre à l'uConsole.
- Sans cartouche : menu Open, Online, Options, Quit. En jeu : un autre menu, avec Save, Load, Tools, Continue, Restart, Options et retour au menu.
- Outils qui **modifient** les fichiers du jeu, seulement dans le dépôt du joueur avec les sources.
- Animation de démarrage façon BIOS, dans le cœur, une fois au lancement, 2 secondes, passable.
- Un jeu malveillant n'atteint ni fichier ni réseau : le jeu tourne dans un processus séparé et privé de droits.
- Mêmes images et mêmes sons que dans le navigateur ; pixels carrés ; tout se fait à la manette.

## Options

### 1. Technique de la fenêtre

| Option | Principe | Pour | Contre |
|---|---|---|---|
| **A. Rust et SDL** | l'essai actuel, réécrit proprement | déjà mesuré fluide sur l'uConsole ; manettes, son et plein écran sur tous les systèmes ; licence libre (zlib) | bibliothèque en C : l'essai utilise le SDL2 déjà présent sur la machine ; sinon, la livrer avec le programme (Windows). SDL2 ou SDL3 : voir dessous |
| B. Rust pur (`winit`, `cpal`, `gilrs`) | trois bibliothèques Rust | pas de C | trois morceaux à accorder ; rien de mesuré chez nous |
| C. Page web emballée (Tauri) | la page actuelle dans une fenêtre | réutilise la page | utilise le moteur web du système ; Tauri signale lui-même des lenteurs et des fenêtres vides sous Linux ; nos navigateurs manquaient deux images sur trois avec Small Time |
| D. Electron | un Chromium livré avec | même rendu partout | programme très lourd ; mêmes lenteurs que Chromium sur l'uConsole (déduit) |

**SDL2 ou SDL3** (question de l'utilisateur, 2026-12-30) : **SDL3**. Le site de SDL annonce que SDL2 ne reçoit plus que des corrections et finira par être retiré. L'uConsole utilise déjà SDL3 sans le
dire : son « SDL2 » est `sdl2-compat`, une traduction vers SDL3. L'essai ne se servait que de quelques fonctions : le passage est petit (estimé). Contre SDL3 : d'anciens Linux ne l'ont pas. Il est donc compilé
dans le programme, ce qui règle aussi Windows ; à vérifier en D1 pour ARM, dont la compilation demandera les fichiers de développement de l'affichage et du son.

### 2. Isolement du jeu

wasmtime enferme déjà le jeu. Il ne suffit pas seul : les listes officielles montrent plusieurs failles **critiques** en 2026 (avril, octobre, décembre), qui laissaient un jeu sortir de sa
boîte. Notre version, 52.0.1, a tous les correctifs publiés au 2026-12-30. D'où un deuxième mur :

```text
programme principal                       processus du jeu, sans droits
menus, fichiers, réseau, outils    <-->   wasmtime, cœur, cartouche
fenêtre, son, manettes                    ni fichier, ni réseau, ni programme
```

| Système | Moyen | Remarque |
|---|---|---|
| Linux | Landlock (fichiers, réseau) et seccomp (appels au système) | sans droits d'administrateur ; Landlock ne bloque le réseau TCP qu'à partir de sa version 4 : seccomp ferme le reste. Noyau de l'uConsole à vérifier |
| Windows | AppContainer | sans réseau ni fichiers par défaut ; à vérifier : wasmtime y fabrique du code pendant le jeu |
| Mac | sandbox d'Apple | à étudier quand un Mac est disponible |

Coût : l'image (300 Ko) et le son passent d'un processus à l'autre 60 fois par seconde, par une mémoire partagée. Estimé bien en dessous d'une milliseconde ; **à mesurer** sur l'uConsole.
Conséquence : lire l'icône et la jaquette d'une cartouche inconnue se fait aussi dans le processus sans droits, sinon une image piégée attaquerait le menu.

### 3. Menus et animation de démarrage

| Option | Principe | Pour | Contre |
|---|---|---|---|
| **A. Écrans dans le cœur** | un module Rust qui dessine avec les fonctions de la console, sur sa propre image | même style partout ; sert aussi au navigateur ; testable par empreintes, sans fenêtre | code à écrire nous-mêmes ; grossit un peu la page |
| B. Une cartouche « système » | le menu est un jeu | le plus élégant | il lui faudrait des droits spéciaux (fichiers, réseau) qu'aucun jeu ne doit avoir |
| C. Bibliothèque d'interface (`egui`) | fenêtres et boutons classiques | rapide à écrire ; bien pour des outils à la souris | autre style ; peu fait pour la manette ; pas dans le navigateur |

L'écran du menu est séparé de la console du jeu : l'ouvrir ne change pas la partie, et une partie rejouée reste identique.

### 4. Outils d'édition

Ce que font les autres : TIC-80 a ses éditeurs de code, d'images, de cartes, de sons et de musique dans le programme. Sa documentation avertit de ne pas modifier la même chose en même temps dans
un éditeur extérieur. **C'est notre cas normal** : l'agent écrit dans les mêmes fichiers que l'utilisateur.

Règles proposées :

- L'outil lit et écrit **les fichiers texte du jeu**, sans format à lui. L'agent voit donc aussitôt ce que l'utilisateur a changé, et l'inverse.
- Il ne réécrit que la partie modifiée : commentaires et ordre des lignes restent.
- Un fichier changé sur le disque depuis son ouverture n'est jamais écrasé : l'outil le recharge, ou demande s'il y a une modification en cours.
- Annuler et refaire ; écriture seulement sur « Save ».

| Outil | Première version | Ensuite |
|---|---|---|
| Planches | dessiner dans une planche texte avec la palette du jeu, zoom, voir les animations | planches PNG, cartes, palettes |
| Musique | écouter chaque piste, changer notes et tempo de `sounds.txt`, voir la lecture avancer | réglage des sons, nouvelle piste |

L'agent reste l'auteur du code : pas d'éditeur de code. Un changement d'image ou de musique demande de reconstruire le jeu : l'outil lance `console build`, puis recharge.

L'écran de 320×240 est petit pour dessiner. Une planche 16×16 agrandie 12 fois y tient (192 pixels), avec la palette à côté. Une piste de 32 pas aussi. Dessiner à la manette est lent : ces outils
seraient d'abord faits pour la souris (l'uConsole a une boule de commande), la manette suffisant pour regarder et écouter.

### 5. Où sont les jeux, et la compilation

- Dépôt du joueur trouvé (le dossier courant ou un de ses parents) : ses jeux dans `games/`, et leurs outils.
- Sinon : les cartouches `.wasm` du dossier où la runtime est lancée, sans outils.
- Une entrée « Other folder… » pour aller chercher ailleurs.
- Lancée depuis le bureau, sans dossier utile : le dernier dossier utilisé.

Un projet reçu d'un inconnu : un jeu Rust exécute du code sur la machine pendant sa compilation (`build.rs`). La runtime ne compile donc jamais d'elle-même un jeu qu'elle vient de trouver, seulement après une
action de l'utilisateur.

### 6. États, signalement et retour en arrière

- **États** : 57 Ko à 1,1 Mo chacun dans nos essais. Proposé : 4 cases par jeu, avec image et date, plus une case automatique en quittant. Ils ne marchent que dans la version exacte du jeu : le
  menu montre ceux d'une ancienne version comme inutilisables, au lieu de les effacer.
- **« Report a problem »** : un fichier avec l'état de départ, les boutons depuis cet état et l'image du moment. `console` le rejoue sans fenêtre. Partir d'un état compte : après un « Load », la
  partie ne se rejoue plus depuis le début.
- **Retour en arrière** : un état toutes les demi-secondes pendant 10 secondes prend au plus 22 Mo (calculé). Faisable ; le temps d'écriture d'un état sur l'uConsole reste à mesurer.

### 7. Livraison

| Système | Sans rien payer | Avec signature |
|---|---|---|
| Linux | archive avec un seul programme ; paquet NixOS dans l'autre projet | inutile |
| Windows | avertissement SmartScreen au premier lancement ; bloqué si Smart App Control est actif | SignPath est gratuit pour un projet libre accepté ; l'offre de Microsoft (10 $ par mois) n'est pas ouverte aux particuliers européens. L'avertissement reste au début dans tous les cas |
| Mac | l'utilisateur doit l'autoriser dans les réglages | compte Apple à 99 $ par an |

Piste à étudier : l'installation par la commande `console` (étape T5 de `plan-toolchains.md`).

## Recommandation

1. **Rust et SDL**, dans `software/`, à partir de ce que l'essai a appris.
2. **Deux processus dès le début** : ajouter l'isolement plus tard obligerait à tout redécouper. wasmtime mis à jour à chaque faille publiée, avec un contrôle dans `tools/check.sh`.
3. **Menus et animation dans le cœur**, partagés avec le navigateur.
4. **Outils dans les mêmes écrans**, après le lecteur complet ; planches d'abord, musique ensuite.
5. **Aucune signature payante** au début ; demander SignPath quand la version Windows existe.

Ordre proposé, qui remplace D1 à D5 :

| Étape | Contenu |
|---|---|
| D1 | un jeu dans son processus isolé, fenêtre et son ; un jeu piégé n'atteint rien ; coût mesuré sur l'uConsole |
| D2 | maquettes animées du démarrage et des menus ; l'utilisateur choisit |
| D3 | démarrage, menu principal, liste des jeux avec jaquettes, Options, menu en jeu, états, message quand un jeu plante |
| D4 | « Report a problem », et rechargement quand le jeu est reconstruit |
| D5 | version Windows |
| D6 | outil pour les planches |
| D7 | outil pour la musique |
| D8 | retour en arrière, captures et vidéos |
| Plus tard | Online, quand le site a son catalogue ; Mac |

**Moment.** D1 et D2 ne dépendent pas du contrat des jeux et peuvent commencer avant P9. D3 attend P8g (nom des boutons). Le reste vient après P9.

## Questions

1. Technique : Rust et SDL ? (recommandation : oui)
2. Outils : à la souris d'abord, la manette suffisant pour regarder et écouter ? (recommandation : oui)
3. Outils : quel premier outil ? (recommandation : les planches)
4. États : 4 cases par jeu, plus une automatique en quittant ? (recommandation : oui)
5. Le navigateur reçoit-il aussi le menu en jeu, avec Save et Load ? (recommandation : l'animation et le menu en jeu oui, plus tard ; pas la liste des jeux, que le site montre déjà)
6. Ordre : D1 et D2 avant le nouveau jeu par un agent neuf, ou après ? (recommandation : après P8g et ce nouveau jeu, qui peuvent encore changer les règles de la console)

## Hors périmètre

Jeu en réseau, filtres d'écran, téléphone (P10b), éditeur de code, site et catalogue (`history/study-website.md`).

## Sources

Consultées le 2026-12-30. « Résumé » : lu à travers le résultat de recherche, page non ouverte.

- Failles de wasmtime : [liste officielle](https://github.com/bytecodealliance/wasmtime/security/advisories), dont
  [CVE-2026-115889](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-897f-g5gm-fmxm),
  [CVE-2026-115893](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-mghf-wjfp-p5xm) et
  [CVE-2026-147386](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-wpp4-fx5c-2pjv) ; [annonce d'avril](https://bytecodealliance.org/articles/wasmtime-security-advisories) (résumé)
- [Landlock, documentation du noyau](https://docs.kernel.org/7.3/userspace-api/landlock.html), [`landlock` pour Rust](https://docs.rs/crate/landlock/latest) (résumés)
- [AppContainer, Microsoft](https://learn.microsoft.com/windows/win32/secauthz/appcontainer-isolation), [`rappct`](https://docs.rs/crate/rappct/latest) (résumés)
- [SDL2 : maintenance et avenir](https://wiki.libsdl.org/SDL2), [`sdl2-compat` dans Fedora](https://packages.fedoraproject.org/pkgs/sdl2-compat/sdl2-compat) (résumés)
- [`sdl3-sys`, licence et versions](https://lib.rs/crates/sdl3-sys) (résumé)
- [Tauri : problèmes d'affichage sous Linux](https://v2.tauri.app/develop/debug/linux-graphics/) (résumé)
- [TIC-80 : éditeur extérieur](https://github.com/nesbox/TIC-80/wiki/External-Editor) (résumé)
- [Signature sous Windows](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options), [SmartScreen](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation) (résumés)
- [Ouvrir une application sur Mac](https://support.apple.com/en-au/102445) ; prix du compte Apple : [guide d'un développeur](https://flaviocopes.com/macos-open-anyway/) (résumés)
- Mesures de l'uConsole et tailles : `plans/journal.md` (V2b, V4), `docs/spec/save-states.md`
