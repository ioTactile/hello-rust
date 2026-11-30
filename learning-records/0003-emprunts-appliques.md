# Emprunts `&mut` et slices appliqués sans clone

L'utilisateur a écrit `add_task(&mut Vec<String>, &str)` et `print_tasks(&[String])`, appelé `add_task` avec un `&String` (deref coercion), et découpé les arguments avec `&args[2..]`, sans aucun `.clone()`. Le modèle propriétaire / vue est donc utilisable en pratique ; la leçon 3 peut s'appuyer sur `&self` / `&mut self` comme application directe des emprunts.

**Evidence**: `tasks/src/main.rs` donne les sorties attendues de la leçon 2. L'utilisateur a demandé une explication de `&args[2..]` (intervalle, slice, pourquoi le `&`), désormais couverte.

**Implications**: la frontière stdout/stderr reste floue : `(no tasks yet)`, qui est une sortie normale, part sur stderr. Le rappeler en échauffement plus tard.
