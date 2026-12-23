
# Entropy & the second law

Some processes happen on their own (gases mix, hot bodies cool) and never
reverse spontaneously, even though energy is conserved either way. The missing
ingredient is **entropy** $S$, a measure of how many microscopic arrangements
(microstates $W$) are consistent with the macroscopic state. Boltzmann's
equation makes this precise:

$$S = k_B \ln W,$$

with $k_B$ the Boltzmann constant. More accessible microstates means higher
entropy. The **second law of thermodynamics** states that for an isolated
system the total entropy never decreases:

$$\Delta S_{\text{universe}} = \Delta S_{\text{sys}} + \Delta S_{\text{surr}} \ge 0.$$

Entropy rises sharply when few microstates are available and flattens as $W$
grows — its logarithmic shape:

```plot
{"title": "Boltzmann entropy S = k ln W (k set to 1)", "xLabel": "number of microstates W", "yLabel": "entropy S (relative)", "xRange": [1, 10], "yRange": [0, 3], "grid": true, "functions": [{"expr": "log(x)", "label": "S = k ln W", "color": "#16a34a"}]}
```

Heat flowing into the surroundings raises *their* entropy by
$\Delta S_{\text{surr}} = -\Delta H_{\text{sys}}/T$ — which is why exothermic
reactions are often (but not always) spontaneous.

```mermaid
flowchart LR
  A["Ordered state (few microstates, low S)"] -->|"spontaneous"| B["Disordered state (many microstates, high S)"]
  B -.->|"never spontaneous in isolation"| A
```

**Next:** combining enthalpy and entropy into one criterion — Gibbs energy.
