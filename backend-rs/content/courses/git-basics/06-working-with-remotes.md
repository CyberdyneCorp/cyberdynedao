# Working with remotes

So far everything is local. A **remote** is a shared copy of the repo (on
GitHub, GitLab, a server) that a team syncs through.

```bash
git clone https://github.com/org/repo.git   # copy a remote locally
git remote -v                                 # list remotes (origin = default)
git fetch                                     # download remote changes (no merge)
git pull                                       # fetch + merge into current branch
git push                                       # upload your commits
git push -u origin feature-login              # first push of a new branch
```

The mental model: `origin/main` is your local snapshot of where the remote's
`main` was at your last fetch. `fetch` updates that snapshot; `merge`/`pull`
integrates it; `push` sends your commits up.

Because Git is distributed, you commit locally as much as you like and push when
ready — no constant server round-trips. The typical team loop:

1. `git pull` to get the latest.
2. Branch, commit your work.
3. `git push` your branch.
4. Open a **pull request** for review, then merge.

If `push` is rejected ("non-fast-forward"), someone pushed before you — `pull`
(integrating their work), resolve any conflicts, then push again.
