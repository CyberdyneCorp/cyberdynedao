
# NumPy arrays & vectorisation

**NumPy** provides the `ndarray`: a fixed-type, contiguous, N-dimensional array
that is far faster and leaner than a Python list for numbers. It underpins
pandas, scikit-learn and almost every scientific library.

```python
import numpy as np
expr = np.array([8.2, 11.4, 6.7, 9.1])
expr.mean()        # 8.85
expr.std()         # spread
np.log2(expr)      # element-wise log2, vectorised
```

**Vectorisation** means applying an operation to a whole array at once in C, with
no Python loop. It is both shorter and often 10–100x faster:

```python
fold_change = treated / control          # element-wise
log_fc = np.log2(fold_change)
upregulated = log_fc > 1                  # boolean mask
genes[upregulated]                        # fancy indexing
```

**Broadcasting** lets arrays of different shapes combine (e.g. subtract a
per-gene mean from a matrix), and 2-D arrays model count matrices
(`genes × samples`):

```python
mat = np.array([[10, 12], [3, 2], [7, 9]])
mat.sum(axis=1)    # total per gene
```

```mermaid
flowchart LR
  A[Python list] -->|np.array| B[ndarray]
  B --> C[vectorised math]
  B --> D[boolean masking]
  B --> E[broadcasting]
```

The speed-up over a pure-Python loop widens as arrays grow — vectorised code
stays roughly linear with a tiny constant:

```plot
{"title": "Vectorised vs loop runtime", "xLabel": "array size (millions)", "yLabel": "relative time", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "0.2*x", "label": "vectorised", "color": "#16a34a"}, {"expr": "x", "label": "Python loop", "color": "#dc2626"}]}
```

**Next:** labelled tables with pandas.
