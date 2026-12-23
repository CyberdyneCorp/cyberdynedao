
# Particle swarm optimization

**Particle swarm optimization (PSO)** is another population method, modelled on
flocking. Each **particle** is a candidate design with a position $\mathbf{x}_i$ and
a velocity $\mathbf{v}_i$. Particles remember their own best position
$\mathbf{p}_i$ (personal best) and share the swarm's best $\mathbf{g}$ (global
best), and each step nudges every particle toward both:

$$\mathbf{v}_i \leftarrow w\,\mathbf{v}_i + c_1 r_1 (\mathbf{p}_i - \mathbf{x}_i)
+ c_2 r_2 (\mathbf{g} - \mathbf{x}_i), \qquad
\mathbf{x}_i \leftarrow \mathbf{x}_i + \mathbf{v}_i.$$

The inertia weight $w$ balances exploration against exploitation; the cognitive
($c_1$) and social ($c_2$) coefficients weight personal vs collective memory.
PSO has few parameters, is trivial to implement, and like a GA needs no gradients.

```python
import numpy as np
def pso(f, lb, ub, n=30, iters=100, w=0.7, c1=1.5, c2=1.5, rng=np.random):
    X = rng.uniform(lb, ub, (n, len(lb)))         # positions
    V = np.zeros_like(X)                           # velocities
    P, Pv = X.copy(), np.array([f(x) for x in X])  # personal bests
    g = P[Pv.argmin()].copy()                      # global best
    for _ in range(iters):
        r1, r2 = rng.random(X.shape), rng.random(X.shape)
        V = w*V + c1*r1*(P - X) + c2*r2*(g - X)
        X = np.clip(X + V, lb, ub)
        fx = np.array([f(x) for x in X])
        better = fx < Pv
        P[better], Pv[better] = X[better], fx[better]
        g = P[Pv.argmin()].copy()
    return g, f(g)
```

The swarm's global-best objective falls quickly then refines as particles cluster
around the optimum.

```plot
{"title": "PSO global-best objective over iterations", "xLabel": "iteration", "yLabel": "global-best objective", "xRange": [0, 30], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.2*x)", "label": "global best", "color": "#2563eb"}]}
```

**Next:** check your understanding of the core methods.
