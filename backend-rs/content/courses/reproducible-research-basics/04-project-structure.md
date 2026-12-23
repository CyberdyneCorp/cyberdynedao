
# Project structure

A predictable layout lets a newcomer — or an automated pipeline — locate code,
data and outputs without guessing. The widely used *Noble (2009)* and
*Cookiecutter Data Science* conventions converge on a few directories:

```mermaid
flowchart TB
  P[project/] --> D[data/raw -> read-only]
  P --> Dp[data/processed -> generated]
  P --> S[src/ -> reusable code]
  P --> N[notebooks/ -> exploration]
  P --> R[results/ -> figures, tables]
  P --> E[environment.yml / requirements.txt]
  P --> Rd[README.md + LICENSE]
```

Three rules carry most of the value:

- **Raw data is sacred and read-only.** Never edit `data/raw/`; every
  transformation writes to `data/processed/` via a script, so the path from raw
  to result is fully traceable.
- **Separate code from outputs.** Anything in `results/` should be *re-creatable*
  by running the code — so it can be safely git-ignored and regenerated.
- **One command to rebuild.** A `Makefile` or `run_all.sh` that turns raw data
  into every figure is the single best reproducibility investment.

A good `README.md` states what the project does, how to install dependencies,
and the one command that reproduces the results.

**Next:** notebooks and literate programming.
