# Stash, cherry-pick & the reflog

Three power tools for everyday flow:

**Stash** — shelve uncommitted work to switch context, then bring it back:

```bash
git stash               # set work aside (working dir goes clean)
git switch main         # do an urgent fix
git switch feature
git stash pop           # reapply your shelved work
```

**Cherry-pick** — copy a single commit from one branch onto another (e.g.
backport a fix to a release branch):

```bash
git cherry-pick a1c2d3e   # apply just that commit here (as a new commit)
```

**Reflog** — Git's safety net. It logs every move of HEAD (commits, switches,
resets, rebases) for ~90 days, so you can recover "lost" commits:

```bash
git reflog                       # list recent HEAD positions
git reset --hard HEAD@{2}        # jump back to where you were 2 moves ago
```

Did a `reset --hard` and panic? The old commit isn't gone — `git reflog` will
show its hash, and `git checkout <hash>` (or branch from it) brings it back.
Internalising the reflog removes the fear of experimenting: in Git, **mistakes
are almost always reversible.**
