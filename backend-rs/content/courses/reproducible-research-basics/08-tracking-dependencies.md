
# Tracking dependencies

Code that "worked last year" usually fails because a dependency changed. Pin the
*exact* versions so the same software stack rebuilds anywhere.

In Python, an environment file or lock file records names **and** versions:

```text
# requirements.txt (pinned)
numpy==1.26.4
pandas==2.2.2
scikit-learn==1.5.0
```

```bash
python -m venv .venv && source .venv/bin/activate
pip install -r requirements.txt
pip freeze > requirements.txt      # snapshot the resolved versions
```

The hazard is **silent version drift** — an unpinned `numpy` resolves to
whatever is newest, and the probability that *all* dependencies still match
falls fast as the number of loose packages grows.

```plot
{"title": "Drift risk vs. number of unpinned packages", "xLabel": "Unpinned packages", "yLabel": "P(environment still matches)", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "P(match)", "color": "#dc2626"}]}
```

Conda's `environment.yml`, R's **renv**, and language-native lock files
(`poetry.lock`, `uv.lock`) all serve the same goal. Commit the lock file so the
environment is part of the version-controlled record.

**Next:** data management and licences.
