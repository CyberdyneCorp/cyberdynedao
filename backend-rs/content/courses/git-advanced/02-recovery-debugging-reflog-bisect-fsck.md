# Recovery & debugging

**Nothing is really lost.** Commits stay in the object store (unreferenced) until
garbage collection, ~90 days later. To recover:

```bash
git reflog                     # every HEAD move; find the lost commit's hash
git branch rescue <hash>       # re-attach it to a branch
git fsck --lost-found          # find dangling commits the reflog missed
```

**Find the commit that introduced a bug** with `git bisect` — a binary search
over history:

```bash
git bisect start
git bisect bad                 # current commit is broken
git bisect good v1.2.0         # this old release worked
# Git checks out the midpoint; you test and mark each:
git bisect good   # or  git bisect bad
# ...repeat; Git halves the range each time...
git bisect reset               # when it names the culprit
```

Across 1,000 commits, bisect finds the offender in ~10 steps instead of 1,000.
You can even automate it: `git bisect run ./test.sh` lets a test script answer
good/bad for you, pinpointing the regression hands-free.

These tools turn "we broke something, somewhere, sometime" into a fast,
mechanical search — and remove the fear of aggressive history editing, because
the reflog has your back.
