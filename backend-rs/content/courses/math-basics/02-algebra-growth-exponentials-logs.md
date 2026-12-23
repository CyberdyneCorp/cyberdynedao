# Algebra: growth, exponentials & logs

Algebra is the grammar of formulas. The shapes that matter most in engineering
and programming are **polynomials**, **exponentials**, and their inverse,
**logarithms**.

## Why growth rate is everything

A program that takes $n^2$ steps and one that takes $2^n$ steps feel the same
for tiny $n$ — then exponential growth explodes. This is the heart of **Big-O**:

```plot
{"title": "Why exponential growth dominates (Big-O)", "xLabel": "input size n", "yLabel": "operations", "xRange": [0, 8], "yRange": [0, 260], "functions": [{"expr": "x*log2(x+1)", "label": "n log n", "color": "#16a34a"}, {"expr": "x^2", "label": "n² (quadratic)", "color": "#2563eb"}, {"expr": "2^x", "label": "2ⁿ (exponential)", "color": "#dc2626"}]}
```

At $n=8$ the quadratic needs 64 steps; the exponential needs 256 — and at
$n=40$ it would outlast the universe. Choosing the green curve over the red one
is what algorithm design is about.

## Exponentials & logarithms

$\log_b$ is the inverse of $b^x$: it answers "how many doublings?". Logarithms
turn multiplication into addition and tame huge ranges (decibels, pH, Richter
scale, log-scale plots). **Exponential decay** $e^{-kt}$ shows up everywhere —
radioactive half-life, a capacitor discharging, a learning-rate schedule:

```plot
{"title": "Exponential decay: half-life / RC discharge", "xLabel": "time t", "yLabel": "amount", "xRange": [0, 10], "yRange": [0, 1.05], "controls": [{"name": "k", "range": [0.1, 2], "value": 0.6, "label": "decay rate k"}], "functions": [{"expr": "exp(-k*x)", "label": "e^(−k t)", "color": "#dc2626"}]}
```

Raise $k$ and it decays faster — a larger rate means a shorter half-life
$t_{1/2} = \ln 2 / k$.

**Next:** reading and reshaping graphs.
