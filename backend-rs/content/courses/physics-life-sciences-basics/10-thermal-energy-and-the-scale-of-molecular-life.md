
# Thermal energy and the scale of molecular life

At the molecular scale, everything jiggles. The **equipartition theorem** assigns
$\tfrac{1}{2} k_B T$ of energy to each quadratic degree of freedom, so a molecule
in solution carries thermal energy of order $k_B T \approx 4.1 \times 10^{-21}$ J
($\approx 0.6$ kcal/mol) at 310 K.

This single number is the reference for molecular biophysics. Whether a structure
holds together depends on the ratio of its binding energy to $k_B T$. The
probability of occupying a state of energy $E$ follows the **Boltzmann factor**
$e^{-E/k_B T}$: states only a few $k_B T$ above the ground state are still
visibly populated, while a barrier of $20\,k_B T$ makes a transition rare.

Thermal motion is also the engine of **diffusion** and the source of the random
kicks that fold proteins and let enzymes find substrates.

```plot
{"title": "Boltzmann occupancy vs energy (units of kT)", "xLabel": "energy E / kT", "yLabel": "relative population", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-x)", "label": "e^(-E/kT)", "color": "#16a34a"}]}
```

Memorise $k_B T$: it is the yardstick for every molecular argument to come.

**Next:** check your understanding with a short quiz.
