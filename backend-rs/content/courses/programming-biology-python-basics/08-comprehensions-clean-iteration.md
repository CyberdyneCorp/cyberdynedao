
# Comprehensions & clean iteration

A **list comprehension** builds a list from an iterable in one readable line. It
replaces the `for`-append pattern and reads like set-builder notation
$\{f(x) : x \in S\}$.

```python
seqs = ["atg", "ggc", "ttt"]
upper = [s.upper() for s in seqs]              # ['ATG', 'GGC', 'TTT']
gc = [ (s.count("g") + s.count("c")) / len(s) for s in seqs ]
```

Add a **filter** clause to keep only some elements — here, long reads:

```python
long_reads = [r for r in reads if len(r) >= 150]
```

**Dictionary comprehensions** build maps; pairing with `zip` is idiomatic:

```python
genes = ["BRCA1", "TP53", "EGFR"]
expr = [8.2, 11.4, 6.7]
table = {g: e for g, e in zip(genes, expr)}
```

```mermaid
flowchart LR
  A[iterable] --> B[expression f x]
  A --> C{condition?}
  C -->|keep| B
  B --> D[new list / dict]
```

Comprehensions are not just shorter — they signal intent ("transform" or
"filter") and are typically faster than an explicit loop because the iteration
runs in optimised C. Reserve plain loops for side effects (writing files,
printing) and complex multi-step logic.

The payoff scales: as a dataset grows, vectorised, comprehension-style code
keeps runtime nearly linear while staying legible.

```plot
{"title": "Comprehension runtime scales linearly", "xLabel": "thousands of reads", "yLabel": "relative time", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "O(n)", "color": "#2563eb"}]}
```

**Next:** check your understanding of the fundamentals.
