# What a matrix is (and represents)

A **matrix** is a rectangular grid of numbers with $m$ rows and $n$ columns (its
**shape** $m\times n$). That one object wears three hats:

1. **A table of data** — rows are records, columns are fields (a spreadsheet, an
   image's pixels, a dataset of samples × features).
2. **A system of equations** — each row is one linear equation.
3. **A linear transformation** — it moves every vector in space in a consistent
   way. This is the view that unlocks everything else.

The key fact: **the columns of a matrix are where the basis vectors land.** A
$2\times2$ matrix $A=\begin{bmatrix} a & b \\ c & d \end{bmatrix}$ sends
$\hat{x}=(1,0)$ to its first column $(a,c)$ and $\hat{y}=(0,1)$ to its second
$(b,d)$. Drag the entries and watch the basis vectors move — *that* is the whole
transformation:

```plot
{"title": "A 2×2 matrix sends x̂, ŷ to its columns", "equal": true, "xRange": [-3, 3], "yRange": [-3, 3], "controls": [{"name": "a", "range": [-2, 2], "value": 1, "label": "a (col 1 x)"}, {"name": "c", "range": [-2, 2], "value": 0.5, "label": "c (col 1 y)"}, {"name": "b", "range": [-2, 2], "value": -0.5, "label": "b (col 2 x)"}, {"name": "d", "range": [-2, 2], "value": 1, "label": "d (col 2 y)"}], "vectors": [{"xExpr": "a", "yExpr": "c", "from": [0, 0], "label": "A·x̂ (col 1)", "color": "#dc2626"}, {"xExpr": "b", "yExpr": "d", "from": [0, 0], "label": "A·ŷ (col 2)", "color": "#16a34a"}]}
```

Some special matrices you'll meet constantly: the **identity** $I$ (leaves
vectors unchanged), **diagonal** (scales each axis), **zero**, **symmetric**
($A = A^T$), and **orthogonal** (rotations/reflections, $A^T A = I$).

**Next:** the day-to-day operations, in MATLAB and Python.
