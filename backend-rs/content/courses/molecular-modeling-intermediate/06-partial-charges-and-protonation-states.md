
# Partial charges and protonation states

Force-field electrostatics need a **partial charge** on every atom, and the right
charges depend on the molecule's **protonation state** — which is not obvious from a
bare structure. Getting these wrong is one of the most common causes of garbage
results.

**Partial charges** are assigned by schemes of increasing rigor: empirical
**Gasteiger** charges (fast), bond-charge **AM1-BCC** (the GAFF/AMBER default for
ligands), and **RESP** fitting to a QM electrostatic potential (the gold standard).
**Protonation state** is governed by each ionizable group's $\text{p}K_a$ relative to
the solution pH; the **Henderson–Hasselbalch** relation gives the fraction
deprotonated, $\frac{[\text{A}^-]}{[\text{HA}]} = 10^{\,\text{pH} - \text{p}K_a}$. At
physiological pH ($\approx 7.4$) aspartate/glutamate are anionic, lysine/arginine
cationic, and **histidine** ($\text{p}K_a \approx 6$) sits on the fence — its
tautomer/charge often must be set by hand or by a tool like **PROPKA** or **H++**.

```mermaid
flowchart LR
  STRUCT["Structure (no H, no charges)"] --> PROT["Assign protonation (pKa vs pH)"]
  PROT --> ADDH["Add hydrogens"]
  ADDH --> CHG["Assign partial charges"]
  CHG --> GAST["Gasteiger"]
  CHG --> AM1["AM1-BCC"]
  CHG --> RESP["RESP (QM ESP fit)"]
```

The titration curve from Henderson–Hasselbalch is a sigmoid centered on the $\text{p}K_a$;
the group is half-ionized exactly at $\text{pH} = \text{p}K_a$:

```plot
{"title": "Fraction deprotonated vs pH", "xLabel": "pH", "yLabel": "fraction deprotonated", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "sigmoid centred at pKa = 5", "color": "#dc2626"}]}
```

**Next:** representing the solvent that surrounds almost every real model.
