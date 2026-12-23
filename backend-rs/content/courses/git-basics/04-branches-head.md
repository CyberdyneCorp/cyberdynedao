# Branches & HEAD

Because a branch is just a pointer, you create one and switch to it instantly:

```bash
git branch feature-login        # create a branch at the current commit
git switch feature-login        # move HEAD onto it (older: git checkout)
git switch -c feature-login     # create + switch in one step
```

Now commits you make move `feature-login` forward while `main` stays put:

```
A ← B ← C            (main)
         \
          D ← E      (feature-login, HEAD)
```

This is the heart of Git's workflow: **isolate work on a branch**, keep `main`
stable and releasable, and integrate when ready. Branches are cheap and
disposable — make one per feature, fix, or experiment.

`git switch main` moves HEAD back; your files change to match that commit. Your
feature work isn't lost — it's safe on its branch until you merge or delete it.

A common beginner fear is "losing work" when switching — Git won't let you
switch with uncommitted changes that would be overwritten; commit or `git stash`
them first (stash is covered in the next course).
