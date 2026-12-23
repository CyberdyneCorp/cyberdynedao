
# Version control with Git

**Git** records snapshots (commits) of your project, so every result is tied to
an exact state of the code. No more `analysis_final_v3_REALLY_final.R`.

```bash
git init
git add analysis.py data/clean.csv
git commit -m "Add cleaning + first regression"
git log --oneline          # the history of snapshots
git diff HEAD~1            # what changed since the last commit
```

Each commit has a unique **SHA-1 hash** (e.g. `a1b9f2c`) you can cite in a
paper — `git checkout a1b9f2c` restores exactly the code that produced a figure.

```mermaid
flowchart LR
  W[Working directory] -->|git add| S[Staging area]
  S -->|git commit| R[Local repository]
  R -->|git push| H[Remote: GitHub/GitLab]
```

Commit **early and often**, with messages that explain *why*. Commit source
code, scripts and small text data; do **not** commit large binaries, secrets,
or generated outputs — those go in `.gitignore`.

```
# .gitignore
__pycache__/
*.RData
results/figures/
.env
```

A clean history is itself documentation: `git log` becomes a lab notebook of
your analysis.

**Next:** structuring a project so others (and tools) can find their way.
