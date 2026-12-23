# Lists, vectors & matrices

A **list** stores several values under one name. In algorithmic logic a list
represents a **vector** (a one-dimensional sequence). A **matrix** is a *list of
lists* — rows and columns.

**Vector / list**

```python
grades = [8.0, 7.5, 9.0]
print(grades[0])     # 8.0  — indexing starts at 0
print(len(grades))   # 3    — how many items

for grade in grades: # iterate over every element
    print(grade)
```

Indexing from **0** is the rule almost every language shares: the first item is
`grades[0]`, the last is `grades[len(grades) - 1]`.

**Matrix — a list of lists**

```python
# a 2-row, 3-column matrix
mat = [
    [1, 2, 3],   # row 0
    [4, 5, 6],   # row 1
]
print(mat[1][2])     # 6  — row 1, column 2
```

To visit every cell you use **nested loops** — an outer loop over rows, an inner
loop over columns:

```mermaid
flowchart TB
  S["Start"] --> OR["for i in rows"]
  OR --> IC["for j in columns"]
  IC --> V["visit mat[i][j]"]
  V --> IC
  IC --> OR
  OR --> E["End"]
```

In Python, `range(10)` produces `0, 1, ..., 9`, so two nested `range` loops
walk a 10×20 matrix. Build matrices safely with `.append` rather than assigning
to an index that doesn't exist yet — you'll do exactly that in the functions
lab and the advanced track.
