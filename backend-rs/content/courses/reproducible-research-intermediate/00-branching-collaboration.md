
# Branching & collaboration

A **branch** is a movable pointer that lets you develop a feature without
disturbing the working `main`. Merging brings the work back together with a full
record of who changed what.

```mermaid
flowchart LR
  M1[main] --> M2[main]
  M1 --> F1[feature: new model]
  F1 --> F2[feature: tests]
  F2 --> PR[Pull request review]
  PR --> M3[merge into main]
  M2 --> M3
```

```bash
git switch -c feature/bootstrap-ci
# ...edit, commit...
git push -u origin feature/bootstrap-ci
# open a Pull Request; a reviewer comments and approves
```

A **Pull/Merge Request** is the unit of peer review for code: a colleague reads
the diff, runs the tests, and approves before it reaches `main`. Keep branches
small and short-lived to avoid painful merge conflicts.

When two people edit the same lines, Git reports a **conflict** and marks both
versions (`<<<<<<<`, `=======`, `>>>>>>>`); you resolve by choosing or combining
them, then committing. Use **tags** (`git tag v1.0.0`) to mark the exact commit
behind a published result, so reviewers can fetch precisely that state.

**Next:** automated testing for scientific code.
