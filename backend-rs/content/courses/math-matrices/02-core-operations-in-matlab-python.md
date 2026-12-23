# Core operations in MATLAB & Python

Matrices are first-class in MATLAB and in Python via **NumPy**. Here are the
operations you'll use daily, side by side. (One gotcha up front: **MATLAB is
1-indexed, NumPy is 0-indexed**.)

## Create, inspect, transpose

**MATLAB**
```matlab
A = [1 2; 3 4];     % 2x2 matrix
size(A)             % 2 2
A(2,1)              % row 2, col 1  -> 3
A'                  % transpose
eye(3)              % 3x3 identity
```

**Python (NumPy)**
```python
import numpy as np
A = np.array([[1, 2], [3, 4]])
A.shape             # (2, 2)
A[1, 0]             # row 2, col 1 -> 3  (0-indexed!)
A.T                 # transpose
np.eye(3)           # 3x3 identity
```

## Multiplication — the big gotcha

Matrix product $(m\times n)(n\times p) = (m\times p)$: the **inner dimensions
must match**, and each entry is a row · column dot product.

| | matrix product | element-wise |
|---|---|---|
| **MATLAB** | `A * B` | `A .* B` |
| **NumPy** | `A @ B` | `A * B` |

⚠️ They're flipped: in MATLAB `*` is the matrix product; in NumPy `*` is
element-wise and `@` is the matrix product. Mixing them up is a classic bug.

## Inverse & solving

To solve $A\vec{x} = \vec{b}$, *don't* invert — use a solver (faster, more
stable):

**MATLAB**
```matlab
x = A \ b;          % backslash: solve A x = b
inv(A)              % inverse (rarely what you want)
det(A)              % determinant
```

**Python (NumPy)**
```python
x = np.linalg.solve(A, b)   # solve A x = b
np.linalg.inv(A)            # inverse
np.linalg.det(A)            # determinant
```

**Next:** the geometry — matrices as transformations.
