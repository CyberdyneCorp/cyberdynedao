# The LMS algorithm

**Least Mean Squares** (Widrow–Hoff, 1960) is the workhorse adaptive algorithm. It
is steepest descent with the cheapest possible gradient estimate: replace the
*expected* gradient $-2(\mathbf{p}-\mathbf{R}\mathbf{w})$ with its **instantaneous**
value at this one sample, $-2\,e[n]\,\mathbf{x}[n]$. The update is three lines:

$$y[n] = \mathbf{w}^\mathsf{T}[n]\,\mathbf{x}[n], \qquad e[n]=d[n]-y[n],$$
$$\boxed{\;\mathbf{w}[n+1] = \mathbf{w}[n] + \mu\,e[n]\,\mathbf{x}[n].\;}$$

That is the whole algorithm: $O(M)$ multiplies per sample, no matrix anywhere. It
is a stochastic-gradient method — the same idea that trains neural nets — and the
direct ancestor of the LMS used in millions of modems and headsets.

**Step size & convergence.** $\mu$ governs everything. For the mean weight to
converge, $0<\mu<\dfrac{2}{\lambda_{\max}}$, and a safe practical bound is
$0<\mu<\dfrac{2}{M\,\mathbb{E}\{x^2\}}$ (inversely proportional to input power and
filter length). The catch with the noisy gradient is **misadjustment**: the
weights never quite settle, they jitter around $\mathbf{w}_{\!o}$, leaving an excess
MSE $\approx \mu M \sigma_x^2 J_{\min}/2$. So:

- **Large $\mu$** → fast convergence, but more misadjustment (noisier solution).
- **Small $\mu$** → low residual error, but slow convergence and slow tracking.

Watch the learning curve trade speed against the noise floor — bigger $\mu$ drops
faster but settles higher:

```plot
{"title": "LMS learning curve: large μ converges fast but to a higher error floor", "xLabel": "iteration n", "yLabel": "mean-square error J(n)", "xRange": [0, 120], "yRange": [0, 10], "controls": [{"name": "mu", "range": [0.02, 0.4], "value": 0.12, "label": "step size μ"}], "functions": [{"expr": "9*exp(-mu*x) + 12*mu", "label": "J(n)", "color": "#2563eb"}], "points": [{"x": 0, "y": 9, "label": "start", "color": "#dc2626", "size": 6}]}
```

The notch in the curve at the right is the misadjustment floor $\propto \mu$ — you
can see it rise as you push $\mu$ up. Eigenvalue spread (coloured input) stretches
the curve out further. The next lesson fixes the most fragile part: the
dependence on input power.

**Next:** normalize the step size.
