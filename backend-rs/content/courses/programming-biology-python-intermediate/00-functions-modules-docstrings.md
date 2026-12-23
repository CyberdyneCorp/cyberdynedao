
# Functions, modules & docstrings

A **function** packages reusable logic behind a name. Define with `def`, return
with `return`, document with a triple-quoted **docstring**:

```python
def gc_content(seq: str) -> float:
    "Fraction of G or C bases in a DNA string (0-1)."
    seq = seq.upper()
    return (seq.count("G") + seq.count("C")) / len(seq)
```

Type hints (`seq: str -> float`) document intent and let tools like **mypy**
catch errors. Use **default arguments** for options and **keyword arguments**
for clarity:

```python
def trim(seq, min_qual=20, max_len=150):
    ...
```

Group related functions into a **module** (`seqtools.py`) and import them:

```python
from seqtools import gc_content, reverse_complement
```

```mermaid
flowchart LR
  A[seqtools.py] --> B[gc_content]
  A --> C[reverse_complement]
  A --> D[translate]
  E[analysis.py] -->|import| A
```

Good functions are **pure** where possible — output depends only on inputs, no
hidden state — which makes them easy to test with `assert gc_content("GGCC") ==
1.0`. Small, named, documented functions are the unit of reproducible science:
each can be verified independently before you trust the pipeline.

**Next:** getting data in and out of files.
