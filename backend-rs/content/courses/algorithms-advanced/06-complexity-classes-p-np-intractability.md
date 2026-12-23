# Complexity classes: P, NP & intractability

Some problems we can solve quickly; others we only know how to **check** quickly.

- **P** — solvable in polynomial time (sorting, shortest paths, matching).
- **NP** — a proposed solution can be *verified* in polynomial time.
- **NP-complete** — the hardest in NP (travelling salesman, SAT, knapsack); a fast algorithm for one would crack them all. Whether $P = NP$ is the famous open question.

Why it matters: brute force over $n$ items is $O(2^n)$ or $O(n!)$ — a wall you hit fast. At $n=20$, $n!$ already exceeds $10^{18}$:

```plot
{"title": "Why brute force fails: polynomial vs exponential vs factorial", "xLabel": "problem size n", "yLabel": "operations", "xRange": [1, 12], "yRange": [0, 4096], "functions": [{"expr": "x^3", "label": "polynomial O(n³)", "color": "#16a34a"}, {"expr": "2^x", "label": "exponential O(2ⁿ)", "color": "#dc2626"}, {"expr": "exp(x*ln(x)-x)", "label": "factorial O(n!)", "color": "#9333ea"}]}
```

For NP-hard problems in practice we use **heuristics**, **approximation algorithms** (provably near-optimal), and solvers (SAT/ILP) — trading a guarantee of optimality for tractable runtime.

**Next:** implement Dijkstra in code.