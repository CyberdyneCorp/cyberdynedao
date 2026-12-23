# Solving the state equation & the transition matrix

Given the state equation $\dot{\mathbf{x}} = A\mathbf{x} + B\mathbf{u}$ with
initial state $\mathbf{x}(0)$, its solution mirrors the scalar case
$\dot x = ax \Rightarrow x(t) = e^{at}x(0)$, but with a **matrix exponential**:

$$\mathbf{x}(t) = \underbrace{e^{At}}_{\Phi(t)}\mathbf{x}(0)
  + \int_0^t e^{A(t-\tau)} B\,\mathbf{u}(\tau)\,d\tau.$$

The matrix $\Phi(t) = e^{At}$ is the **state-transition matrix**: it propagates
the free (unforced) state forward in time. It is defined by the series

$$e^{At} = I + At + \frac{(At)^2}{2!} + \frac{(At)^3}{3!} + \cdots,$$

and satisfies $\dot\Phi = A\Phi$, $\Phi(0) = I$, and $\Phi(t_2-t_1) =
\Phi(t_2)\Phi(-t_1)$.

If $A$ is diagonalisable as $A = V\Lambda V^{-1}$ with eigenvalues $\lambda_i$,
then $e^{At} = V e^{\Lambda t} V^{-1}$, so each **mode** evolves as
$e^{\lambda_i t}$. The free response is a blend of these modes. For a stable
real eigenvalue $\lambda < 0$ the mode decays; here is $e^{\lambda t}$ for a
couple of decay rates:

```plot
{"title": "Modes of the free response x(t) = e^(λt) x(0)", "xLabel": "time t", "yLabel": "mode amplitude", "xRange": [0, 6], "yRange": [0, 1.05], "functions": [{"expr": "exp(-0.5*x)", "label": "λ = -0.5 (slow decay)", "color": "#2563eb"}, {"expr": "exp(-1.5*x)", "label": "λ = -1.5 (fast decay)", "color": "#dc2626"}], "points": [{"x": 0, "y": 1, "label": "x(0)", "color": "#16a34a", "size": 6}]}
```

The eigenvalues of $A$ therefore set *how fast* and *in what shape* the system
moves — which is exactly the stability story next.

**Next:** stability from the eigenvalues of A.
