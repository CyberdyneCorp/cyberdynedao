# History surgery

Before sharing work, you can **clean up** local commits into a tidy story.

**Amend** the last commit (fix the message or add a forgotten file):

```bash
git add forgotten.py
git commit --amend -m "Add login validation"
```

**Interactive rebase** rewrites a *range* of commits — reorder, edit, drop, or
**squash** several into one:

```bash
git rebase -i HEAD~4        # edit the last 4 commits
```

You get an editor listing the commits with actions:

```
pick   a1c  Add login form
squash b2d  fix typo            # fold into the commit above
squash c3e  fix another typo
reword d4f  Add validation      # change this message
```

Result: three messy commits become one clean "Add login form" plus a reworded
"Add validation" — a reviewable history instead of a trail of "fix typo".

Same golden rule as rebase: **only rewrite commits you haven't pushed.** The
goal isn't a fake history — it's a *readable* one: each commit a coherent,
self-contained change that compiles and passes tests. Reviewers (and `git
bisect`, in the next course) reward you for it.
