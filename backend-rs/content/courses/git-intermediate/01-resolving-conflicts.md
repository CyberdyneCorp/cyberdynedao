# Resolving conflicts

A conflict happens when two branches change **the same lines** (or one edits a
file the other deleted). Git can't guess your intent, so it pauses and marks the
clash:

```
<<<<<<< HEAD
greeting = "Hello"
=======
greeting = "Hi there"
>>>>>>> feature-login
```

- Everything between `<<<<<<<` and `=======` is **your** side (current branch).
- Between `=======` and `>>>>>>>` is the **incoming** side.

To resolve: **edit the file** to the version you want (keep one, the other, or a
combination), delete the conflict markers, then:

```bash
git add app.py        # mark this file resolved
git status            # see remaining conflicts
git commit            # (merge) or: git rebase --continue
```

Tips that prevent pain:
- **Pull/rebase often** — small, frequent integrations conflict less than one
  giant merge.
- Use a **merge tool** (`git mergetool`, or your IDE's 3-way view) for messy
  conflicts.
- `git merge --abort` / `git rebase --abort` backs out cleanly if you want to
  start over.

Conflicts feel scary at first but are routine — they're just Git asking a
question only you can answer.
