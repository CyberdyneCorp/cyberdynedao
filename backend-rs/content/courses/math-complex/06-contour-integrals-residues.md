# Contour integrals & residues

In the complex plane we integrate along **paths (contours)**. Two results make
this a superpower.

- **Cauchy's theorem:** the integral of an analytic function around any closed
  loop is **zero** — what's inside doesn't matter if it's smooth.
- **Residue theorem:** if the function has **poles** (blow-ups) inside the loop,
  the integral is $2\pi i$ times the sum of the **residues** at those poles.

A pole is where a function shoots to infinity, like $1/z$ at the origin — here is
its magnitude $|1/z|$, a spike:

```plot
{"mode": "3d", "title": "A pole: |1/z| spikes to infinity at z = 0", "xRange": [-2, 2], "yRange": [-2, 2], "zRange": [0, 4], "azimuth": 40, "elevation": 30, "zLabel": "|1/z|", "surfaces": [{"expr": "1/sqrt(x^2 + y^2 + 0.06)", "color": "#9333ea"}]}
```

The astonishing payoff: hard **real** integrals (e.g. $\int_{-\infty}^{\infty}
\frac{dx}{1+x^2} = \pi$) are evaluated instantly by closing a contour in the
complex plane and summing residues. This is the standard tool for inverse Laplace
and Fourier transforms.

**Next:** poles, transforms & stability.
