
# Temperature, heat capacity & the Boltzmann distribution

Temperature is not "amount of heat" — it is a measure of the *average* thermal
energy per molecule. Energy is quantized into levels, and at thermal equilibrium
the fraction of molecules in a level of energy $\varepsilon_i$ follows the
**Boltzmann distribution**:

$$\frac{n_i}{N} = \frac{g_i\,e^{-\varepsilon_i / k_B T}}{q}, \qquad q = \sum_i g_i\,e^{-\varepsilon_i/k_B T},$$

where $q$ is the molecular **partition function** and $g_i$ the degeneracy. As
$T$ rises, higher levels become populated. The population of an excited level
*decays exponentially* with its energy at fixed temperature:

```plot
{"title": "Relative population vs level energy (Boltzmann factor, kT=2)", "xLabel": "level energy ε (relative)", "yLabel": "relative population", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "exp(−ε/kT)", "color": "#dc2626"}]}
```

**Heat capacity** $C$ measures how much energy a substance must absorb to raise
its temperature by one kelvin: $C_p = (\partial H/\partial T)_p$ and
$C_V = (\partial U/\partial T)_V$. Larger molecules have more vibrational and
rotational modes to store energy, so they have larger heat capacities.

```mermaid
flowchart LR
  E0["Ground level (most populated)"] --> E1["Level 1 (fewer)"]
  E1 --> E2["Level 2 (fewer still)"]
  E2 --> E3["Level 3 (rare)"]
  T["Raise T"] -.->|"populates higher levels"| E2
```

**Next:** put it to the test — the Basics checkpoint quiz.
