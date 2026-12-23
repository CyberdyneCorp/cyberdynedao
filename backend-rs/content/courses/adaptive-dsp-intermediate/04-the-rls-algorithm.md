# The RLS algorithm

**Recursive Least Squares** takes a different stance from LMS. Instead of chasing
the *expected* error with a noisy gradient, it **exactly** minimises the
accumulated weighted least-squares error at every step:

$$J[n] = \sum_{i=0}^{n} \lambda^{\,n-i}\,\big(d[i]-\mathbf{w}^\mathsf{T}[n]\mathbf{x}[i]\big)^2,$$

where $0<\lambda\le 1$ is the **forgetting factor** that down-weights old data
(a memory of $\approx 1/(1-\lambda)$ samples). RLS keeps a running inverse of the
correlation matrix, $\mathbf{P}[n]\approx\mathbf{R}^{-1}$, and updates it via the
matrix-inversion lemma — effectively solving the normal equations recursively:

$$\mathbf{k}[n]=\frac{\mathbf{P}[n-1]\mathbf{x}[n]}{\lambda+\mathbf{x}^\mathsf{T}[n]\mathbf{P}[n-1]\mathbf{x}[n]},\quad
\mathbf{w}[n]=\mathbf{w}[n-1]+\mathbf{k}[n]\,e[n].$$

**The pay-off: speed.** RLS converges in roughly $2M$ iterations — essentially
*independent of the eigenvalue spread* that cripples LMS on coloured inputs.
Where LMS crawls, RLS snaps to the optimum:

```plot
{"title": "RLS converges in ~2M iterations vs LMS's eigenvalue-limited crawl", "xLabel": "iteration n", "yLabel": "mean-square error J(n)", "xRange": [0, 120], "yRange": [0, 10], "functions": [{"expr": "9*exp(-0.06*x) + 0.3", "label": "LMS (slow on coloured input)", "color": "#94a3b8"}, {"expr": "9*exp(-0.45*x) + 0.3", "label": "RLS (fast, spread-insensitive)", "color": "#2563eb"}]}
```

**The cost.** Nothing is free:

- **Computation** — $O(M^2)$ per sample versus LMS's $O(M)$. For long filters this
  is the difference between feasible and not.
- **Numerical stability** — the $\mathbf{P}$ recursion can lose symmetry / positive-
  definiteness and blow up; production code uses **square-root / QR-RLS** forms.
- **Memory** — the $M\times M$ matrix $\mathbf{P}$.

**Rule of thumb:** LMS/NLMS for cheap, long, well-behaved problems; RLS when fast
convergence or tracking of fast changes justifies the quadratic cost.

**Next:** put LMS to work cancelling noise.
