# Commits as a graph

Each commit points to its **parent**, forming a chain — actually a **directed
acyclic graph (DAG)**. A commit records: a snapshot of the files, the
parent(s), author, timestamp, message, and a unique **hash id** derived from all
of that.

A linear history:

```
A ← B ← C   (each arrow = "child points to parent")
        ↑
       main  (a branch is just a movable pointer to a commit)
        ↑
       HEAD  (where you are now)
```

Two key ideas:

- A **branch** is nothing but a lightweight, movable **pointer** to a commit —
  that's why branching in Git is instant and cheap.
- **HEAD** is a pointer to your current branch (hence the current commit).

When you commit, Git creates a new node, sets its parent to the current commit,
and moves the branch pointer (and HEAD) forward to it. When you branch, it just
writes a new pointer at the same commit. Understanding "pointers to nodes in a
DAG" makes branching, merging, and even rebasing feel obvious — you'll build
this graph in code next.
