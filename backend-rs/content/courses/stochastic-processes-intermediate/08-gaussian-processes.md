\
# Gaussian processes

A process $X(t)$ is **Gaussian** if every finite collection
$\{X(t_1), \dots, X(t_n)\}$ is **jointly Gaussian**. Jointly Gaussian RVs are
specified *entirely* by their mean vector and covariance matrix — so a Gaussian
process is fully described by just $m_X(t)$ and $R_X(t_1, t_2)$.

Three properties make them the cornerstone of the theory:

1. **WSS ⇔ SSS.** Because only first and second moments exist as free
   parameters, wide-sense stationarity implies strict-sense stationarity.
2. **Uncorrelated ⇒ independent.** For jointly Gaussian variables $\rho = 0$
   really does mean independence — the converse that fails in general.
3. **Closed under LTI filtering.** A linear system driven by a Gaussian process
   outputs a Gaussian process; only $m$ and $R$ change.

The marginal at any instant is the familiar bell curve; jointly, two instants
follow a 2-D Gaussian whose tilt is set by $\rho = R_X(\tau)/R_X(0)$:

```plot
{"title": "Marginal of a Gaussian process at one instant", "xLabel": "x", "yLabel": "density", "xRange": [-5, 5], "yRange": [0, 0.45], "functions": [{"expr": "exp(-x^2/2)/sqrt(2*pi)", "label": "f(x) = N(0, R_X(0))", "color": "#2563eb"}], "points": [{"x": 0, "y": 0, "label": "mean m_X", "color": "#dc2626", "size": 6}]}
```

Thermal noise is, to excellent approximation, a **Gaussian white** process — so
this family is not a mathematical convenience but the physics of real receivers.

**Next:** when can a single recording stand in for the whole ensemble?
