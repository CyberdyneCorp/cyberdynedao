
# Gibbs free energy & spontaneity

At constant temperature and pressure we want a single property of the *system*
that tells us whether a change is spontaneous, without bookkeeping the
surroundings. That property is the **Gibbs free energy**:

$$G = H - TS, \qquad \Delta G = \Delta H - T\,\Delta S.$$

The criterion is simple: a process at constant $T,p$ is spontaneous when
$\Delta G < 0$, at equilibrium when $\Delta G = 0$, and non-spontaneous when
$\Delta G > 0$. The $-T\Delta S$ term is why temperature can flip spontaneity:
an endothermic reaction with $\Delta S > 0$ becomes spontaneous above the
crossover temperature $T = \Delta H/\Delta S$.

Plotting $\Delta G$ versus temperature for $\Delta H>0,\ \Delta S>0$ shows the
line crossing zero — below it the reaction is forbidden, above it allowed:

```plot
{"title": "ΔG = ΔH − TΔS vs temperature (ΔH=6, ΔS=1)", "xLabel": "temperature T (relative)", "yLabel": "ΔG (relative)", "xRange": [0, 12], "yRange": [-6, 6], "grid": true, "functions": [{"expr": "6 - 1*x", "label": "ΔG; spontaneous where ΔG < 0", "color": "#2563eb"}]}
```

```mermaid
flowchart TB
  Q{"Sign of ΔG = ΔH − TΔS?"}
  Q -->|"ΔG < 0"| S["Spontaneous (forward)"]
  Q -->|"ΔG = 0"| E["At equilibrium"]
  Q -->|"ΔG > 0"| N["Non-spontaneous (reverse favoured)"]
```

**Next:** how molecules share energy across available levels — the Boltzmann
distribution.
