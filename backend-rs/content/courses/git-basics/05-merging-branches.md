# Merging branches

When a branch is ready, you **merge** it back. Two scenarios:

**Fast-forward** — if `main` hasn't moved since you branched, Git just slides
`main`'s pointer forward to your branch tip. No new commit, perfectly linear:

```
before:  A ← B ← C (main)  ⋯  C ← D ← E (feature)
after :  A ← B ← C ← D ← E (main)        # pointer moved up
```

**Merge commit** — if *both* branches advanced, Git creates a new commit with
**two parents** that ties the histories together:

```
A ← B ← C ← F (main)
     \        \
      D ← E ← M (merge commit, parents = F and E)
```

```bash
git switch main
git merge feature-login        # ff if possible, else a merge commit
```

If the same lines changed on both sides, you get a **merge conflict** — Git
marks the clashing regions and asks you to choose; you resolve, `git add`, and
commit. (Conflict resolution and the merge-vs-rebase debate are the start of the
Intermediate course.) Delete the branch after merging: `git branch -d
feature-login`.
