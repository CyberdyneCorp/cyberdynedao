
# Build automation with Make

Manual, remembered steps are the enemy of reproducibility. **GNU Make** encodes
the dependency graph between files: a *target* is rebuilt only when a *
prerequisite* is newer, so `make` always produces an up-to-date result from the
minimum work.

```makefile
results/figure1.png: src/plot.py data/processed/clean.csv
	python src/plot.py

data/processed/clean.csv: src/clean.py data/raw/measurements.csv
	python src/clean.py

all: results/figure1.png
```

```bash
make all      # builds clean.csv (if stale) then figure1.png
```

Make reads this as a graph and rebuilds in the correct order:

```mermaid
flowchart LR
  R[data/raw/measurements.csv] --> C[src/clean.py]
  C --> P[data/processed/clean.csv]
  P --> Pl[src/plot.py]
  Pl --> F[results/figure1.png]
```

Because the recipe is the *single source of truth* for "how to rebuild
everything", `make all` on a fresh clone regenerates every output deterministi-
cally. This one file converts a pile of scripts into a pipeline.

**Next:** scaling pipelines with Snakemake.
