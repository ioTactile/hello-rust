# Structs, enums et méthodes acquis ; stdout/stderr toujours flou

L'utilisateur a fait la leçon 3 et son bonus : `Task` avec `new`/`render`/`complete(&mut self)`, `enum Command` et `Command::parse`, `match` exhaustif dans `main`. Il a trouvé seul `tasks.last_mut().unwrap().complete()` pour atteindre le dernier élément en écriture.

**Evidence**: `tasks/src/main.rs` après la leçon 3. Trois écarts : `render` utilise `""` au lieu de `" "` (donne `[]`), `complete()` est appelé sur chaque tâche ajoutée, et `(no tasks yet)` comme l'usage partent encore sur stderr malgré la liste de contrôle.

**Implications**: la question stdout/stderr revient en échauffement de la leçon 4 ; si elle échoue encore, en faire un exercice dédié (redirections `>` / `2>`). `unwrap()` déjà utilisé spontanément : la leçon 4 explique quand l'éviter.
