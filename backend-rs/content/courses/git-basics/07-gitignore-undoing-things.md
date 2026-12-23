# .gitignore & undoing things

**Don't commit everything.** Build output, dependencies, secrets, and local
config shouldn't be in the repo. A **`.gitignore`** file lists patterns Git will
skip:

```
node_modules/
__pycache__/
*.log
.env            # NEVER commit secrets
build/
```

(Already-tracked files aren't ignored retroactively — `git rm --cached` them
first.)

**Undoing**, from safest to most destructive:

```bash
git restore app.py             # discard unstaged changes to a file
git restore --staged app.py    # unstage (keep the edits)
git commit --amend             # fix the LAST commit (message or contents)
git revert <commit>            # make a NEW commit that undoes an old one (safe, shareable)
git reset --hard <commit>      # move the branch back, DISCARDING changes (dangerous)
```

The golden rule: **`revert` for public history, `reset` for local-only.** Once
you've pushed, prefer `revert` — rewriting shared history (with `reset` or
rebase) breaks everyone else's clones. And almost nothing is truly lost in
Git: the **reflog** remembers where HEAD has been, so even a bad `reset` is
usually recoverable (covered in Advanced).
