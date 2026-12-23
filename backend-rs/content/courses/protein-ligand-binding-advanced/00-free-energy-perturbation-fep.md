
# Free-energy perturbation (FEP)

FEP computes the free-energy difference between two states (e.g. ligand A and
ligand B) coupled by a parameter $\lambda$ that morphs one Hamiltonian into the
other, $H(\lambda) = (1-\lambda)H_A + \lambda H_B$. The **Zwanzig equation**
gives the exact relation between adjacent states:

$$\Delta G_{A\to B} = -RT \ln \left\langle \exp\!\left(-\frac{H_B - H_A}{RT}\right)\right\rangle_A$$

The average is over configurations sampled from state $A$. This is exact only if
the two states **overlap** in phase space; if B's important configurations are
rarely visited by A, the exponential average is dominated by a few snapshots and
the estimate is biased. The fix is **windows**: insert intermediate $\lambda$
values so neighbours overlap, then sum the steps.

```mermaid
flowchart LR
  A["λ=0 (ligand A)"] --> W1["λ=0.25"] --> W2["λ=0.5"] --> W3["λ=0.75"] --> B["λ=1 (ligand B)"]
  B --> SUM["ΔG = Σ ΔG(λ_i → λ_{i+1})"]
```

Good overlap means the energy-difference distributions of neighbouring windows
share substantial area:

```plot
{"title": "Overlap of neighbouring λ-window energy distributions", "xLabel": "ΔU (kT)", "yLabel": "probability", "xRange": [-6, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-(x+1)*(x+1)/2)", "label": "window i", "color": "#2563eb"}, {"expr": "exp(-(x-1)*(x-1)/2)", "label": "window i+1", "color": "#dc2626"}]}
```

Modern FEP+ (Schrödinger) and open tools (GROMACS, OpenFE) reach ~1 kcal/mol RMSE
on congeneric series — true predictive power.

**Next:** the continuous-path alternative, thermodynamic integration.
