# Fantasy Console

Fantasy console orientée agents : un joueur décrit son jeu à un LLM, qui l'écrit, le teste et le corrige. Web d'abord, testable en local, jeux en WebAssembly écrits dans plusieurs langages (TypeScript et Rust en premier).

## État

Démarrage le 28 décembre 2026. Phase d'étude : des prototypes testent les choix d'architecture.
Étapes : `plans/PLAN.md` ; étude : `plans/study-console-architecture.md`.

## Organisation du dépôt

```
README.md      → présentation
CLAUDE.md      → consignes pour Claude
plans/         → études et plans (PLAN.md fait autorité), journal.md (historique), history/ (plans terminés)
docs/          → documentation et notes
docs/spec/     → fiches de référence de la console, une par partie
docs/sources/  → documents de référence, indexés dans son README
tools/         → scripts utilitaires : check.sh vérifie tout
.claude/skills/ → méthodes de travail pour les agents
reference/     → dépôts clonés et gros documents, ignoré par git
prototypes/    → code d'essai jetable de la phase d'étude, avec ses commandes de compilation
software/      → code du logiciel et ses tests (vide pendant la phase d'étude)
```

## Langue

Documentation en français ; code, noms de fichiers et messages de commit en anglais.

## Licence

MIT, voir `LICENSE`.
