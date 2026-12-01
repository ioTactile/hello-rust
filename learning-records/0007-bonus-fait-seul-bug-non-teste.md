# Le bonus est fait seul, mais un bug passe sans test

Après la leçon 7, le code ne recopie pas la solution : le bonus `--file` est fait sans aide (avec `global = true` en plus, nommé `option`). En revanche, `done` utilise `tasks.get_mut(number.get())` sans `- 1` : `done 1` coche la tâche 2 (reproduit). Les 10 tests passent, car aucun ne couvre la logique de `done`, enfouie dans `run` entre lecture et écriture de fichier. `CommandFactory` était importé hors du module de tests (avertissement non traité).

**Evidence**: code de `tasks/src/main.rs` après la leçon 7 ; reproduction avec A, B, C : `done 1` → `Done: B`, `done 3` → `Error: no task #3`.

**Implications**: l'autonomie progresse, la recopie n'est plus le problème principal. Le point faible devient la vérification : lire les avertissements, tester la logique métier. Leçon 8 : extraire `complete_task` et faire échouer le test avant de corriger. Continuer à relire le code rendu en début de leçon.
