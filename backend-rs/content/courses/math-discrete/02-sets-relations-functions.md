# Sets, relations & functions

**Sets** collect distinct objects; from them we build **relations** and
**functions**, the scaffolding of databases and type systems.

## Relations

A **relation** pairs elements (a subset of $A \times B$). Special kinds run all
of CS:

- **Equivalence relation** (reflexive, symmetric, transitive) → partitions a set
  into classes (hashing buckets, "same-as").
- **Partial order** (reflexive, antisymmetric, transitive) → dependency graphs,
  build/topological order, version constraints.

## Functions: injective, surjective, bijective

A **function** maps each input to one output. It is **injective** (one-to-one)
if distinct inputs give distinct outputs, **surjective** (onto) if it hits every
output, and **bijective** if both — a perfect pairing (the meaning of "same
size", and what an invertible/lossless map needs).

$f(x)=x^2$ over the reals is **not** injective — $-2$ and $2$ both map to $4$
(so it has no inverse without restricting the domain):

```plot
{"title": "Not injective: x² sends −2 and 2 to the same output", "xLabel": "x", "yLabel": "f(x)", "xRange": [-3, 3], "yRange": [0, 9], "functions": [{"expr": "x^2", "label": "f(x) = x²", "color": "#2563eb"}], "points": [{"x": -2, "y": 4, "label": "(−2, 4)", "color": "#dc2626", "size": 7}, {"x": 2, "y": 4, "label": "(2, 4)", "color": "#dc2626", "size": 7}]}
```

Cardinality even ranks infinities: the integers are countable, the reals are
not — why "most" real numbers are uncomputable.

**Next:** counting things — combinatorics.
