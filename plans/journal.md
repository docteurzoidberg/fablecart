# Journal

Historique détaillé des plans du projet : mesures, essais, raisons, écarts, cotes et décisions remplacées. Entrée la
plus récente en tête. **Pas relu par défaut** : on y cherche (`grep` sur l'identifiant d'étape ou un mot) la raison
d'une décision ou une ancienne valeur. L'état courant est dans les plans.

## 2026-12-28 — plan-prototypes P3

Prototype `prototypes/p3-typescript`, avec les hôtes de P2. Mesure sur téléphone reportée en P9b.

**Résultat.** Le jeu de P2 réécrit en TypeScript (deux fichiers) donne 600 empreintes identiques en natif, dans Chromium
159 et dans Firefox 162. Même chose pour 1 000 sprites, et pour un essai qui affiche `Date.now()`, `Math.random()`,
`Math.sin` et `Math.exp` (ce dernier pas essayé sous Firefox). L'assemblage se fait avec un `PATH` vide : ni Node, ni
compilateur C.

**Erreurs.** Type : `main.ts:6:25: error TS2345…`. Exécution : message, puis pile `enemy.ts:6:26`, `main.ts:10:8`,
identique dans les deux hôtes. `fetch` et un nom de bouton inconnu sont refusés avant le lancement.

**Temps moyen d'une image** (Ryzen 5 5600G ; une image dure 16,7 ms) :

| Jeu | Chromium | Firefox |
|---|---|---|
| Rust | 0,04 ms | 0,02 ms |
| TypeScript | 0,14 ms | 0,08 ms |
| TypeScript, 1 000 sprites | 0,46 ms | 0,55 ms |

**Tailles.** Moteur de script 721 Ko (286 Ko compressé), plus que les 503 Ko mesurés dans l'étude avec un autre paquet.
Le jeu lui-même ajoute 4 Ko. Vérification et assemblage : 0,06 s.

**Choix faits.** Types effacés par des espaces (`swc_ts_fast_strip`), donc pas de source map. Chaque fichier devient une
section `res:CHEMIN` de la cartouche, lue par deux nouvelles fonctions (`resource_size`, `resource_read`). `fail`
permet au jeu de s'arrêter avec un message ; le kit Rust s'en sert pour les `panic`. Les appels système de QuickJS sont
remplacés dans le moteur : horloge calée sur le numéro d'image, hasard de la console.

## 2026-12-28 — plan-prototypes P2

Prototype `prototypes/p2-abi`. Machine : Ryzen 5 5600G, WSL2 et Windows.

**Résultat.** 600 images avec les mêmes entrées : empreintes identiques en natif (wasmtime 52), dans Chromium 159 sans
fenêtre et dans Firefox 162 sous Windows. Le jeu utilise exprès des flottants, `sin`, `sqrt` et le hasard. Contrôle
négatif : une entrée décalée d'une image est détectée à l'image 61. Boucle infinie arrêtée en 2 s dans les deux hôtes,
contrat inconnu refusé dans les deux (Chromium et natif ; ces deux cas n'ont pas été essayés sous Firefox).

**Mesures.** 600 images, empreintes comprises : 48 ms en natif, 71 ms dans Chromium, 59 ms dans Firefox. Tailles : cœur
36 Ko, jeu 33 Ko, hôte natif 8 Mo. Aucune mesure sur téléphone.

**Choix faits.** La version du contrat est dans le nom du module importé (`console_v0`). Les fonctions à nombres vont
directement du jeu au cœur ; les blocs (sprite, texte, journal) sont copiés par la page, 64 Ko au plus. L'arrêt d'un jeu
bloqué se fait par `epoch` en natif et par un chien de garde de la page qui termine le Worker sur le web.

**Limites connues, à reprendre dans la spécification.** Les fonctions WASM refusées (GC, threads, SIMD relâché) et la
limite de mémoire de 16 Mo ne sont pas encore contrôlées. Le délai de 2 s est un temps réel : il dépend de la machine.
La compilation de l'hôte natif prend 1 à 3 minutes à cause de wasmtime.

## 2026-12-28 — plan-prototypes P1

Squelette créé avec `nouveau-projet` (partie Logiciel, visibilité « publié plus tard »), puis licence MIT, dossier
`prototypes/` et `PLAN.md` réécrit en chapeau (étapes G1 à G3). Cible `wasm32-unknown-unknown` installée par rustup
(rustc 1.100.1). `prototypes/p1-empty-cart` se compile, se charge dans Node 22 et ses exports `init` et `update`
s'appellent sans erreur. Aucun commit : dépôt initialisé seulement.
