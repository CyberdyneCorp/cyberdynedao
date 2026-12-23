# The three areas

Git has three places your work lives, and `add`/`commit` move it between them:

```
  working directory   →  staging area (index)  →  repository
      (edit files)         (git add)               (git commit)
```

- **Working directory** — your actual files, where you edit.
- **Staging area** — a *draft* of your next commit. You choose exactly what goes
  in with `git add`, so a commit can be a focused, logical change rather than
  "everything I touched".
- **Repository** — the committed history (the `.git` folder).

A typical first session:

```bash
git init                      # create a repo in this folder
git status                    # see what's changed / staged
git add app.py                # stage one file
git add .                     # or stage everything changed
git commit -m "Add greeting"  # snapshot the staged changes
git log --oneline             # view history
```

**Good commits** are small, focused, and have a clear message in the imperative
mood ("Add login validation", not "fixed stuff"). The first line is a ≤50-char
summary; add a blank line then detail if needed. Future-you reading `git log`
will be grateful.
