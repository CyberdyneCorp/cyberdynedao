# Git internals: the object model

Under `.git`, Git is a simple **content-addressed key-value store**. Four object
types, each named by the **hash of its content**:

- **blob** — the contents of a file (no name, just bytes).
- **tree** — a directory listing: names → blob/tree hashes (this is where
  filenames live).
- **commit** — points to one **tree** (the snapshot), parent commit(s), author,
  and message.
- **tag** — an annotated pointer to a commit.

```
commit ──tree──▶ tree ──▶ blob (app.py)
   │                 └──▶ blob (README)
   └─parent─▶ commit ...
```

The crucial property: a Git object's id **is** the hash of its content
(historically SHA-1, moving to SHA-256). So:

- **Identical content → identical hash → stored once.** Deduplication is free.
- **Any change → different hash all the way up** to the commit, so history is
  **tamper-evident**: you can't alter a past file without changing every
  descendant commit's id.

```bash
git cat-file -p HEAD        # see the commit object (tree, parent, author)
git cat-file -p <tree>      # see a directory listing
```

This is why two branches with the same file share storage, and why a commit hash
uniquely pins an *entire* project state. You'll model content-addressing next.
