\
# Multivariate statistics & PCA

With several variables, the **covariance matrix** $\Sigma$ captures every
pairwise relationship: variances on the diagonal, covariances off it.

```python
import numpy as np

rng = np.random.default_rng(0)
# Three correlated features stacked as columns of an (n, 3) matrix.
X = rng.multivariate_normal(
    mean=[0, 0, 0],
    cov=[[3, 2, 0.5],
         [2, 2, 0.3],
         [0.5, 0.3, 1]],
    size=500,
)

# np.cov expects variables in ROWS, so transpose:
Sigma = np.cov(X, rowvar=False)        # 3×3 sample covariance matrix
corr = np.corrcoef(X, rowvar=False)    # 3×3 correlation matrix
```

**Principal Component Analysis (PCA)** finds the directions of greatest variance
by **eigen-decomposing** the covariance matrix. The eigenvectors are the
principal axes; the eigenvalues are the variance along each:

```python
# 1. Centre the data (PCA needs zero-mean columns).
Xc = X - X.mean(axis=0)

# 2. Covariance, then eigen-decomposition (eigh: symmetric matrices).
cov = np.cov(Xc, rowvar=False)
eigvals, eigvecs = np.linalg.eigh(cov)        # ascending eigenvalues

# 3. Sort descending → principal components first.
order = np.argsort(eigvals)[::-1]
eigvals, eigvecs = eigvals[order], eigvecs[:, order]

# 4. Variance explained by each component.
explained = eigvals / eigvals.sum()
print(np.round(explained, 3))                 # e.g. [0.78 0.16 0.06]

# 5. Project onto the top 2 components (dimensionality reduction).
scores = Xc @ eigvecs[:, :2]                  # shape (500, 2)
```

The cumulative variance explained typically rises steeply, then flattens — a
"scree" shape that tells you how many components to keep:

```plot
{"title": "PCA scree: cumulative variance explained vs components kept", "xLabel": "components kept", "yLabel": "cumulative variance", "xRange": [0, 3.2], "yRange": [0, 1.05], "functions": [{"expr": "1", "label": "100%", "color": "#94a3b8"}], "points": [{"x": 1, "y": 0.78, "label": "1 comp: 78%", "color": "#2563eb", "size": 7}, {"x": 2, "y": 0.94, "label": "2 comps: 94%", "color": "#2563eb", "size": 7}, {"x": 3, "y": 1.0, "label": "3 comps: 100%", "color": "#dc2626", "size": 7}]}
```

```mermaid
flowchart LR
    A[Centre the data] --> B[Covariance matrix Σ]
    B --> C[Eigen-decompose Σ]
    C --> D[Sort by eigenvalue]
    D --> E[Project onto top components]
```

**Next:** fitting parameters by maximising likelihood.
