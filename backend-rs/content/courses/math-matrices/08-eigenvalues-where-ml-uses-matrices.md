# Eigenvalues & where ML uses matrices

## Eigenvectors: directions a matrix only stretches

Most vectors change direction under a transform. A special few — the
**eigenvectors** — stay on their own line and are merely scaled by a factor, the
**eigenvalue** $\lambda$: $A\vec{v} = \lambda\vec{v}$. For $A=\mathrm{diag}(2,\tfrac12)$, drag the angle: at $0°$ and $90°$ the output $A\vec v$ stays parallel to $\vec v$ — those are the eigen-directions:

```plot
{"title": "Eigenvectors: directions A only scales (A = diag(2, 0.5))", "equal": true, "xRange": [-3, 3], "yRange": [-3, 3], "controls": [{"name": "th", "range": [0, 180], "value": 30, "label": "vector angle (°)"}], "vectors": [{"xExpr": "cos(rad(th))", "yExpr": "sin(rad(th))", "from": [0, 0], "label": "v", "color": "#2563eb"}, {"xExpr": "2*cos(rad(th))", "yExpr": "0.5*sin(rad(th))", "from": [0, 0], "label": "A·v", "color": "#dc2626"}]}
```

Eigen-analysis powers **PCA** (principal directions of data), **PageRank** (the
web's dominant eigenvector), vibration modes, and stability analysis. The
**SVD** generalises it to any matrix.

## Machine learning *is* matrix math

- **Data is a matrix** $X$: rows = samples, columns = features. A batch of 256
  images is one big array.
- **A dense (fully-connected) layer** computes $\vec{y} = W\vec{x} + \vec{b}$ —
  a matrix–vector product. A whole batch is one **matrix–matrix** product
  $Y = XW^T + b$. The learned **weights** $W$ are matrices.
- **Convolutions** unroll into matrix multiplies (`im2col`); **embeddings** are
  rows looked up from a big matrix; **attention** is
  $\mathrm{softmax}(QK^T/\sqrt{d})\,V$ — three matrix products.
- **Dimensionality reduction & recommenders** are **matrix factorization**
  (SVD / low-rank).

This is *why* GPUs and TPUs exist: they are giant matrix-multiply engines.
Training a network is mostly a storm of $A\,B$ and its gradient — the
[[backpropagation]] you saw in the Optimization course.

**Next:** build the operations yourself in code.
