# Notes

- Leçons et fiches rédigées en français ; code (identifiants, messages du CLI) en anglais.
- Toujours ancrer une notion dans son équivalent TypeScript.
- Sessions de 45-60 min : une leçon peut couvrir plusieurs petites notions liées, plus un exercice dans `tasks/`.
- Le projet fil rouge vit dans `./tasks/` (créé par l'utilisateur pendant la leçon 1).
- Ouvrir les leçons depuis WSL avec `explorer.exe "$(wslpath -w <fichier>)"`.
- Chaque leçon commence par 2-3 questions de rappel sur les leçons précédentes (espacement).
- Leçon 9 faite (closures, Fn/FnMut/FnOnce, iter/iter_mut/into_iter, paresse, filter/count/collect, retain, enumerate avant filter ; update_task avec closure, list --pending, clear). Prochaine piste : lifetimes (amorcées par `Result<&Task, String>`), puis modules (découper main.rs). Échauffement leçon 10 : itérateur paresseux, iter vs iter_mut, pourquoi retain exige un Vec.
- Quiz leçon 4 : 5/10. L'utilisateur tend à recopier les solutions : privilégier les exercices de prédiction, et des tests fournis comme consigne. Après la leçon 6, l'utilisateur a demandé explicitement la solution : en fournir une, repliée, en fin d'exercice, et insister sur les points de la liste de contrôle qui font lire des erreurs.
- Ensuite : lifetimes, modules, `ok_or_else` (closures maintenant vues).
- Le score aux quiz n'est donné que si on le demande : toujours le demander en fin de réponse.
