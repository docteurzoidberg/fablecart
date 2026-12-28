# Journal

Historique détaillé des plans du projet : mesures, essais, raisons, écarts, cotes et décisions remplacées. Entrée la
plus récente en tête. **Pas relu par défaut** : on y cherche (`grep` sur l'identifiant d'étape ou un mot) la raison
d'une décision ou une ancienne valeur. L'état courant est dans les plans.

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
