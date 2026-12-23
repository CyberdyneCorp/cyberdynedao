
# Predator-prey and interacting populations

Coupled species are modelled with **systems** of differential equations. The
classic **Lotka-Volterra** predator-prey model is
$$\frac{dN}{dt} = \alpha N - \beta N P, \qquad
\frac{dP}{dt} = \delta N P - \gamma P$$
where $N$ is prey, $P$ predators. Prey grow exponentially but are eaten at a
rate proportional to encounters $NP$; predators die off but reproduce on the
prey they consume. The result is **sustained oscillations**: prey rise,
predators follow, prey crash, predators starve, and the cycle repeats — seen in
the lynx-hare records.

The basic model is idealised (neutral cycles, no prey ceiling). Realistic
variants add **logistic prey growth** and a saturating **Holling type-II
functional response** (predators saturate at high prey density, just like
Michaelis-Menten). Analysing the equilibria and their Jacobian eigenvalues
reveals whether the coexistence point is a stable spiral, a centre, or a stable
limit cycle.

```plot
{"title": "Predator-prey oscillation (prey abundance over time)", "xLabel": "time", "yLabel": "prey density N", "xRange": [0, 18], "yRange": [-1.5, 1.5], "grid": true, "functions": [{"expr": "sin(x)", "label": "cyclic prey dynamics (schematic)", "color": "#16a34a"}]}
```

**Next:** epidemic dynamics with the SIR model.
