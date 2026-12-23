# Version control with Git

Scripts and analyses evolve; **Git** records every version so you can see what
changed, when, and why — and recover anything. A Git repository tracks
**snapshots** (commits), each pointing to its parent, forming a history graph.

The core daily loop:

```bash
git init                      # start tracking this folder
git add analysis.py           # stage a change for the next snapshot
git commit -m "Add QC step"   # record it with a message
git log --oneline             # browse history
```

**Branches** let you develop a feature or try an idea without disturbing the
working version; **merging** brings it back:

```bash
git switch -c feature/trim    # create and move to a branch
# ... edit, commit ...
git switch main
git merge feature/trim        # integrate the work
```

Collaborate through a **remote** (GitHub, GitLab): `git push` uploads commits,
`git pull` fetches and integrates others' work. A good `.gitignore` keeps large
data and generated outputs out of the repo — version the **code**, not the
gigabytes.

```mermaid
flowchart LR
    A[main] --> B[commit]
    B --> C[commit]
    C -->|switch -c| D[feature]
    D --> E[commit]
    E -->|merge| C
```

**Next:** managing running processes.
