# Option, match imbriqué et retour par expression acquis

L'utilisateur a écrit seul le squelette de `tasks` : `match` sur `args.get(1)`, `match` imbriqué sur `command.as_str()`, bras `_` par défaut, et `usage()` qui renvoie sa valeur par la dernière expression. La leçon 2 peut donc s'appuyer sur `Option` et `match` sans les réexpliquer.

**Evidence**: `tasks/src/main.rs` passe les cinq cas de la liste de contrôle de la leçon 1. L'utilisateur a aussi utilisé `if let Some(task) = args.get(2)`, que la leçon n'enseignait pas.

**Implications**: les erreurs sont écrites avec `println!` au lieu de `eprintln!`, donc la distinction stdout/stderr n'est pas encore ancrée : la remettre en rappel dans la leçon 2. Le passage d'une demande d'aide (« je ne comprends pas comment obtenir Usage ») à une solution complète montre qu'un exemple TS équivalent suffit à débloquer.
