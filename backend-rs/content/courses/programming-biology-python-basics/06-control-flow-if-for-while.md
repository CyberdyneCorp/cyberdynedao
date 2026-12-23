
# Control flow: if, for, while

Programs make decisions and repeat work.

**Conditionals** branch on truth values:

```python
gc = 0.62
if gc > 0.6:
    label = "GC-rich"
elif gc < 0.4:
    label = "AT-rich"
else:
    label = "balanced"
```

**`for` loops** iterate over any sequence — the natural way to walk a genome in
codons:

```python
dna = "ATGCGTAAA"
protein = ""
for i in range(0, len(dna) - 2, 3):
    codon = dna[i:i+3]
    protein += translate(codon)   # using a codon table dict
```

`range(start, stop, step)` produces integers; `enumerate` pairs an index with
each item; `zip` walks two lists in lockstep (e.g. positions and qualities).

**`while` loops** repeat until a condition fails — useful for convergence, such
as iterating a logistic population model until the change is tiny:

```python
N, r, K = 2.0, 0.5, 100.0
while abs(r * N * (1 - N / K)) > 1e-3:
    N += r * N * (1 - N / K)
```

Bounded logistic growth is the classic S-curve such a loop traces:

```plot
{"title": "Logistic population growth", "xLabel": "time", "yLabel": "population N", "xRange": [0, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "N(t)/K", "color": "#16a34a"}]}
```

Use `break` to exit early and `continue` to skip an iteration (e.g. ambiguous
`N` bases).

**Next:** the comprehensions that make Python concise.
