# Fantasy Console : consignes pour Claude

Fantasy console orientée agents : un joueur décrit son jeu à un LLM, qui l'écrit, le teste et le corrige. Web d'abord, testable en local, jeux en WebAssembly écrits dans plusieurs langages (TypeScript et Rust en premier).

**`plans/PLAN.md` fait autorité** : études et plans au format commun (skill `etude-plan`), état des étapes et point
de reprise tenus à jour au fil du travail (skill `reprise` en début et en fin de séance). Toute décision y est
consignée avec sa date, pas seulement dans la conversation.

## Langue

- Code, identifiants, commentaires, messages affichés, noms de fichiers et de dossiers, scripts, clés des fichiers de
  données, messages de commit : **anglais**.
- Documents (`README.md`, `plans/`, `docs/`, README des dossiers) et échanges : **français**.
- Le rappeler dans chaque brief de sous-agent.

## Méthode

- **Projet au stade du cadrage** (à retirer quand ce n'est plus le cas) : pas d'achat, de commande, de flash ni
  d'impression sans demande explicite.
- Les choix de conception reviennent à l'utilisateur : présenter les options avec une recommandation, ne pas trancher
  seul. Une décision consignée dans le plan ne se rediscute pas sans élément nouveau.
- **Sources** : les faits techniques viennent de documents rangés dans `docs/sources/` et indexés dans son
  `README.md`, ou de liens notés avec leur date. Citer la source, signaler ce qui est déduit ou estimé.
- `reference/` : dépôts clonés et documents volumineux, ignoré par git, en lecture seule. La commande qui recrée
  chaque entrée (URL, commit) est notée dans `docs/sources/README.md`.
- `archive/` : dossier local ignoré par git.

## Parties du projet et outils

<!-- nouveau-projet:parts=software -->
### Logiciel (appli, web, outils, serveur)

- **Logiciel** : commande de test notée dans « Vérifications » dès le premier code, lancée avant de dire qu'un changement est fini. Python : venv `.venv/` à la racine, ignoré par git.

<!-- nouveau-projet:end -->

## Publication

Le dépôt est privé pour l'instant et sera publié plus tard. Les fichiers publiés ne renvoient à aucun fichier privé ni chemin personnel : ces renvois vont dans `CLAUDE.local.md` (ignoré par git). Avant une publication, vérifier qu'aucune adresse, clé, chemin `/mnt/c/Users/…` ni donnée personnelle ne sort.

## Vérifications

Une commande de vérification par sous-projet, à lancer avant de dire qu'un changement est fini :

- `prototypes/` : commandes de compilation et d'essai dans `prototypes/README.md`. Code jetable, jamais repris tel quel
  dans `software/`.

## Git

- Branche `main`. Commit seulement à la demande de l'utilisateur, message en anglais.
- Un fichier produit par un script ne se modifie pas à la main : modifier le script et le relancer.
