# Notes

- Leçons et fiches rédigées en français ; code (identifiants, messages du CLI) en anglais.
- Toujours ancrer une notion dans son équivalent TypeScript.
- Sessions de 45-60 min : une leçon peut couvrir plusieurs petites notions liées, plus un exercice dans `tasks/`.
- Le projet fil rouge vit dans `./tasks/` (créé par l'utilisateur pendant la leçon 1).
- Ouvrir les leçons depuis WSL avec `explorer.exe "$(wslpath -w <fichier>)"`.
- Chaque leçon commence par 2-3 questions de rappel sur les leçons précédentes (espacement).
- Leçon 5 faite (tests, prédictions sur Option/Result). Leçon 6 prévue : traits (`Display` à la place de `render`, `FromStr` à la place de `from_line`, retour sur les derives). Échauffement : `?` sur Option vs Result, `ok_or`, `get_mut` vs index.
- Quiz leçon 4 : 5/10. L'utilisateur tend à recopier les solutions : privilégier les exercices de prédiction et demander le score des prédictions.
- Ensuite : `clap` et `serde` (dépendances), lifetimes, iterateurs/closures (pas encore vus : `map`, `ok_or_else` évités jusqu'ici).
- Le score aux quiz n'est donné que si on le demande : toujours le demander en fin de réponse.
