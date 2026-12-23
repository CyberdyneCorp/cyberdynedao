# Reproducible environments: conda and venv

"It works on my machine" is the enemy of science. Different versions of Python,
NumPy, or `samtools` give different numbers. **Environments** isolate a project's
exact dependencies so it runs identically elsewhere.

Python's built-in **virtualenv** handles pure-Python packages:

```bash
python -m venv .venv
source .venv/bin/activate
pip install numpy==1.26 pandas==2.2
pip freeze > requirements.txt   # pin exact versions
```

For bioinformatics, **conda** (via the fast `mamba`, with the **bioconda**
channel) is dominant because it installs non-Python tools and their C libraries
too:

```bash
conda create -n align -c bioconda -c conda-forge bwa samtools=1.20
conda activate align
conda env export > environment.yml   # full, reproducible spec
```

Sharing `environment.yml` or `requirements.txt` lets a collaborator recreate
your exact stack. The growth of dependency conflicts as a project ages is real —
pinning versions tames it. As a project accumulates packages, the chance of a
clash without pinning rises sharply.

```plot
{"title": "Risk of version conflicts vs unpinned dependencies", "xLabel": "number of unpinned packages", "yLabel": "conflict probability", "xRange": [0, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "P(conflict)", "color": "#dc2626"}]}
```

**Next:** versioning your code with Git.
