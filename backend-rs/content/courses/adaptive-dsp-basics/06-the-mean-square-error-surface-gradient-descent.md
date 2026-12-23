# The mean-square-error surface & gradient descent

Because $J(\mathbf{w})$ is a **quadratic** in the weights, its graph is a
**bowl** (a paraboloid). With one weight it is a parabola; with two it is an
elliptical bowl whose single minimum is the Wiener solution $\mathbf{w}_{\!o}$.
The bowl's shape is set entirely by $\mathbf{R}$: its **eigenvalues** are the
curvatures along the principal axes.

Here is a 1-D slice of the bowl. The minimum sits at $w_o$; the curvature is the
input power. Slide the candidate weight and read off the error:

```plot
{"title": "MSE surface J(w): a quadratic bowl with minimum at the Wiener weight", "xLabel": "filter weight w", "yLabel": "J(w) = mean-square error", "xRange": [-3, 5], "yRange": [0, 12], "controls": [{"name": "w", "range": [-3, 5], "value": -2, "label": "candidate weight w"}], "functions": [{"expr": "1 + 1.5*(x-1)^2", "label": "J(w)", "color": "#2563eb"}], "points": [{"xExpr": "w", "yExpr": "1 + 1.5*(w-1)^2", "label": "current weight", "color": "#dc2626", "size": 7}, {"x": 1, "y": 1, "label": "minimum: Wiener w_o, J_min", "color": "#16a34a", "size": 6}]}
```

**Steepest descent.** To reach the bottom without inverting $\mathbf{R}$, step
**downhill** — opposite the gradient — at each iteration:

$$\mathbf{w}_{k+1} = \mathbf{w}_k - \mu\,\nabla J(\mathbf{w}_k) = \mathbf{w}_k + 2\mu\big(\mathbf{p}-\mathbf{R}\mathbf{w}_k\big).$$

The **step size** $\mu$ is the whole story: too small and convergence crawls; too
large and the iterates overshoot and **diverge**. Stability requires
$0<\mu<\dfrac{1}{\lambda_{\max}}$ (with $\lambda_{\max}$ the largest eigenvalue of
$\mathbf{R}$), and the *slowest* mode converges at a rate set by the
**eigenvalue spread** $\lambda_{\max}/\lambda_{\min}$ — i.e. by how coloured the
input is. The error falls geometrically toward $J_{\min}$:

```plot
{"title": "Steepest descent: error decays toward J_min each iteration", "xLabel": "iteration k", "yLabel": "excess MSE J(k) − J_min", "xRange": [0, 40], "yRange": [0, 10], "controls": [{"name": "rate", "range": [0.05, 0.6], "value": 0.2, "label": "convergence rate (∝ μ)"}], "functions": [{"expr": "10*exp(-rate*x)", "label": "J(k) − J_min", "color": "#2563eb"}]}
```

Steepest descent still needs $\mathbf{R}$ and $\mathbf{p}$. The **adaptive** trick
of the next course is to replace them with cheap *instantaneous* estimates from
the live data.

**Next:** what "adaptive" actually buys us.
