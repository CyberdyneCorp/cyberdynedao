# Submodules & monorepos

Two answers to "how do we manage many projects?"

**Submodules** — embed one repo inside another, pinned to a specific commit:

```bash
git submodule add https://github.com/org/lib.git vendor/lib
git submodule update --init --recursive   # after cloning the parent
```

The parent records *which commit* of the sub-repo it uses, so builds are
reproducible. The cost: submodules are fiddly — you must update and commit the
pointer deliberately, and contributors forget to `--init`. Good for vendoring a
dependency you occasionally bump.

**Monorepo** — one big repo holding many projects/services, sharing tooling and
atomic cross-project commits. Used at huge scale (Google, Meta). Benefits:
unified history, easy refactors across boundaries, one CI. Costs: the repo grows
huge and needs tooling (build systems like Bazel, sparse/partial checkouts) to
stay fast.

**Polyrepo** (one repo per project) is the opposite trade-off: independence and
small repos, but cross-cutting changes span many PRs and versioning gets
complex.

There's no universal winner — choose by team size, how coupled the projects
are, and your tolerance for tooling investment. Many orgs run a pragmatic mix.
