
# From affinity to free energy

Affinity is just a free energy in disguise. The standard binding free energy is

$$\Delta G^{\circ} = -RT \ln K_a = RT \ln K_d$$

where $K_a = 1/K_d$ is the association constant, $R = 8.314$ J/(mol·K) and $T$ is
absolute temperature. A more negative $\Delta G^{\circ}$ means tighter binding.

At $T = 298$ K, $RT \approx 0.593$ kcal/mol, so every factor-of-ten improvement
in $K_d$ buys only about $1.36$ kcal/mol of binding free energy. That logarithmic
relationship is why moving from micromolar to nanomolar (a 1000-fold gain) costs
roughly $4$ kcal/mol — a small energy that medicinal chemists fight hard for.

```plot
{"title": "Binding free energy vs affinity", "xLabel": "−log10(Kd)  (pKd)", "yLabel": "−ΔG° (kcal/mol)", "xRange": [3, 12], "yRange": [0, 18], "grid": true, "functions": [{"expr": "1.364*x", "label": "−ΔG° = 1.364·pKd", "color": "#16a34a"}]}
```

The key takeaway: affinity differences we care about are tiny on the scale of a
molecule's total energy. Predicting binding *in silico* therefore demands methods
accurate to about $1$ kcal/mol — the famous "chemical accuracy" target.

**Next:** splitting free energy into enthalpy and entropy.
