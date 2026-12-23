
# Boltzmann populations of conformers

Knowing conformer energies is not enough; we want their **relative populations** at
a temperature $T$. Statistical mechanics gives the **Boltzmann distribution**: the
probability of conformer $i$ with energy $E_i$ is
$$p_i = \frac{e^{-E_i / k_B T}}{\sum_j e^{-E_j / k_B T}}$$
where $k_B$ is Boltzmann's constant and the denominator is the **partition function**.
A relative energy $\Delta E$ above the lowest conformer gives a population ratio
$e^{-\Delta E / k_B T}$.

At room temperature $k_B T \approx 0.59\,\text{kcal/mol}$ ($\approx 2.5\,\text{kJ/mol}$).
So a conformer only $\sim 1.4\,\text{kcal/mol}$ higher is already about ten-fold less
populated, and anything more than a few $k_B T$ above the minimum is essentially
invisible. Strictly, populations depend on **free energy** $G$, which adds an
**entropy** term; many software defaults approximate this with potential energy plus
a vibrational/entropic correction.

```mermaid
flowchart LR
  ENERGIES["Conformer energies E_i"] --> BOLTZ["Boltzmann weighting exp(-E/kT)"]
  BOLTZ --> Z["Partition function (normalise)"]
  Z --> POP["Populations p_i"]
  POP --> AVG["Boltzmann-averaged property"]
```

The occupancy of a higher state falls exponentially with its energy gap, scaled by
temperature — the core of the distribution:

```plot
{"title": "Population ratio vs energy gap", "xLabel": "delta E / kT", "yLabel": "relative population", "xRange": [0, 6], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-1*x)", "label": "exp(-deltaE/kT)", "color": "#2563eb"}]}
```

**Next:** assigning the partial charges and protonation states models depend on.
