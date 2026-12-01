# `undo` ajouté seul et testé, mais `--help` et une consigne oubliés

Après la leçon 8, tout l'exercice est fait : 15 tests, `clippy` propre, `cargo fmt` respecté. La sous-commande `undo` a été ajoutée sans qu'on la demande, avec `undo_task` et son test. En revanche, `undo_task` duplique `complete_task` à une ligne près, `Undo` et `Import` n'ont pas de `///` (descriptions vides dans `--help`), et le test `save_then_load` écrit toujours un `.txt` (consigne de l'étape 4 sautée). Pendant l'exercice, l'erreur `trailing characters` (lecture de `tasks.txt` comme JSON avant l'import) a bloqué l'utilisateur : il a fallu l'expliquer.

**Evidence**: `tasks/src/main.rs` après la leçon 8 ; sortie de `cargo run -- --help`.

**Implications**: l'autonomie se confirme, et les tests suivent maintenant le code. Restent : lire la sortie réelle (`--help`) et ne pas sauter les petites consignes. Leçon 9 : la duplication sert de motivation aux closures (`update_task`). Une erreur de format au chargement mérite d'être lue jusqu'à sa source (quelle fonction a lu quel fichier).
