# Combinatorics: counting

Counting possibilities is everywhere — probabilities, hash collisions, password
strength, algorithm complexity.

- **Product rule:** independent choices multiply ($n$ options then $m$ → $nm$).
- **Permutations** (order matters): $P(n,k) = \dfrac{n!}{(n-k)!}$.
- **Combinations** (order doesn't): $\dbinom{n}{k} = \dfrac{n!}{k!(n-k)!}$.

Factorials explode — $13!$ already exceeds a billion — which is why brute-forcing
arrangements (e.g. the travelling salesman by hand) is hopeless and why we need
clever algorithms.

## Pascal's triangle → the bell curve

The binomial coefficients $\binom{n}{k}$ are the rows of **Pascal's triangle**
($\binom{n}{k} = \binom{n-1}{k-1} + \binom{n-1}{k}$). Plotted for $n=10$ they
already trace a bell — the discrete root of the Normal distribution (CLT):

```plot
{"title": "Binomial coefficients C(10, k) → a bell shape", "xLabel": "k", "yLabel": "C(10, k)", "xRange": [0, 10], "yRange": [0, 270], "grid": true, "series": [{"points": [[0, 1], [1, 10], [2, 45], [3, 120], [4, 210], [5, 252], [6, 210], [7, 120], [8, 45], [9, 10], [10, 1]], "label": "C(10, k)", "color": "#2563eb"}], "points": [{"x": 5, "y": 252, "label": "peak C(10,5)=252", "color": "#dc2626", "size": 6}]}
```

**Inclusion–exclusion** corrects for overlap: $|A\cup B| = |A|+|B|-|A\cap B|$ —
the logic behind `OR` selectivity in query planners and the sieve methods of
number theory.

**Next:** recurrences and induction.
