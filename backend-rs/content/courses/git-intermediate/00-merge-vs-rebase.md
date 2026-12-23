# Merge vs rebase

Two ways to integrate a branch — the most argued-about topic in Git.

**Merge** keeps history exactly as it happened, adding a merge commit:

```
A ← B ← C ← M (main)
     \      /
      D ← E       (feature)
```

Truthful, non-destructive, but the graph gets tangled with many merge commits.

**Rebase** *replays* your branch's commits on top of the latest target, as if
you'd started from there — giving a clean, linear history:

```
before:  A ← B ← C (main)        after rebase onto main:
              \                    A ← B ← C ← D' ← E'
               D ← E (feature)            (feature, replayed)
```

```bash
git switch feature
git rebase main         # replay feature's commits on top of main
```

Note `D'`/`E'` are **new commits** (new hashes) — rebase **rewrites history**.

**The golden rule of rebase:** never rebase commits you've already pushed and
others may have based work on — you'd diverge from their copies. Rebase **local,
unpushed** work to tidy it; **merge** to integrate shared branches. Many teams:
rebase your feature onto main to keep it current, then merge it in.
