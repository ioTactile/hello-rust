# Mission: Rust

## Why
Être capable d'écrire des outils en Rust au travail, en partant d'un solide bagage TypeScript. Le fil rouge est un CLI de gestion de tâches (`tasks`), construit leçon après leçon.

## Success looks like
- Écrire, compiler et faire évoluer `tasks` seul (ajout, liste, suppression de tâches persistées dans un fichier).
- Expliquer ownership, borrowing et lifetimes avec ses propres mots, et corriger les erreurs du borrow checker sans tâtonner.
- Modéliser un domaine avec structs, enums et traits, et gérer les erreurs avec `Result` et `?`.
- Utiliser des crates de l'écosystème (clap, serde) et tester le code avec `cargo test`.
- Proposer en confiance Rust pour un petit outil interne au travail.

## Constraints
- Vient de TypeScript : comparer systématiquement avec les équivalents TS.
- Sessions de 45 à 60 minutes, espacées.
- Ubuntu sous WSL2, VS Code.

## Out of scope
- Async, `unsafe`, macros procédurales et embarqué, tant que le CLI n'en a pas besoin.
