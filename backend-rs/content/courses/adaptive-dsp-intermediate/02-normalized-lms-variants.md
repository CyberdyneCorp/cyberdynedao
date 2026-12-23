# Normalized LMS & variants

Plain LMS has a flaw: the stable range of $\mu$ depends on the **input power**,
which we may not know and which changes (think speech — loud then quiet). Pick
$\mu$ for loud passages and it crawls on quiet ones; pick it for quiet and it
**diverges** when the input gets loud.

**Normalized LMS (NLMS).** Divide the step by the current input energy so the
*effective* step is power-independent:

$$\mathbf{w}[n+1] = \mathbf{w}[n] + \frac{\tilde\mu}{\;\varepsilon + \|\mathbf{x}[n]\|^2\;}\;e[n]\,\mathbf{x}[n].$$

Now $\tilde\mu$ is **dimensionless** and stability is simply $0<\tilde\mu<2$
(with $\tilde\mu\approx 1$ a good default). The small constant $\varepsilon$ guards
against dividing by zero during silence. NLMS converges faster than LMS for
non-stationary, time-varying-power inputs and is the version actually deployed in
most echo cancellers.

**Other useful variants:**

- **Sign-LMS / sign-error / sign-sign** — replace $e$ or $\mathbf{x}$ by their sign.
  Cheaper (no multiplies) and more robust to impulsive noise; used in
  ultra-low-power hardware.
- **Leaky LMS** — add a tiny decay, $\mathbf{w}[n+1]=(1-\mu\gamma)\mathbf{w}[n]+\mu e\mathbf{x}$.
  Prevents weight drift when the input lacks excitation.
- **Variable step size** — start big to acquire, shrink to refine; a scheduled or
  error-driven $\mu$ gets the best of both worlds.
- **Block / frequency-domain LMS** — process a block via the FFT, slashing cost
  for long filters (room echo paths can be thousands of taps).

NLMS curing the power sensitivity is shown below — the same effective rate at two
very different input levels:

```plot
{"title": "NLMS: same effective convergence at very different input powers", "xLabel": "iteration n", "yLabel": "mean-square error J(n)", "xRange": [0, 80], "yRange": [0, 10], "functions": [{"expr": "9*exp(-0.09*x) + 0.4", "label": "loud input (NLMS)", "color": "#2563eb"}, {"expr": "9*exp(-0.085*x) + 0.4", "label": "quiet input (NLMS)", "color": "#16a34a"}]}
```

NLMS is the safe default. When you need the *fastest possible* convergence
regardless of cost, you reach for RLS.

**Next:** the RLS algorithm.
