
# Thermodynamics and free energy in cells

Biology runs on **free energy**, not raw energy. The Gibbs free energy
$G = H - TS$ combines enthalpy and entropy; a process is spontaneous when
$\Delta G < 0$. For a reaction, $\Delta G = \Delta G^\circ + RT \ln Q$, where $Q$
is the reaction quotient, so even an unfavourable $\Delta G^\circ$ can be driven
forward by keeping products low and reactants high.

Cells exploit this with **coupling**: an endergonic reaction is paired with ATP
hydrolysis ($\Delta G^\circ \approx -30$ kJ/mol, but $\approx -50$ kJ/mol in vivo)
so the sum is negative. The second law still holds — local order is paid for by
exporting entropy as heat to the surroundings.

At equilibrium $\Delta G = 0$, which links the standard free energy to the
equilibrium constant: $\Delta G^\circ = -RT \ln K_{eq}$.

```plot
{"title": "Free energy vs equilibrium constant", "xLabel": "K_eq", "yLabel": "-ΔG° / RT", "xRange": [0.2, 20], "yRange": [-2, 3], "grid": true, "functions": [{"expr": "log(x)", "label": "ln K_eq", "color": "#2563eb"}]}
```

A tenfold shift in $K_{eq}$ costs only $\sim 5.9$ kJ/mol — free energy is a
logarithmic ledger.

**Next:** how molecules spread by diffusion.
