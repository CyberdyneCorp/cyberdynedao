
# Enthalpy, entropy and the binding signature

The binding free energy decomposes into enthalpic and entropic parts:

$$\Delta G = \Delta H - T\Delta S$$

**Enthalpy** ($\Delta H$) reflects the strength of the new interactions formed —
hydrogen bonds, salt bridges, van der Waals contacts. **Entropy** ($\Delta S$)
captures changes in disorder: the ligand and protein lose translational and
rotational freedom (unfavourable), but releasing ordered water from the binding
site into bulk solvent is strongly favourable (the **hydrophobic effect**).

Two ligands can reach the *same* $\Delta G$ by very different routes — one
enthalpy-driven, one entropy-driven. This "thermodynamic signature", measured by
**isothermal titration calorimetry (ITC)**, guides optimisation: enthalpic
binders are often considered higher quality because specific polar contacts are
harder to achieve than burying greasy surface.

```mermaid
flowchart LR
  G["ΔG (affinity)"] --> H["ΔH: H-bonds, salt bridges, vdW"]
  G --> S["−TΔS"]
  S --> S1["loss of ligand/protein motion (unfavourable)"]
  S --> S2["water release / hydrophobic effect (favourable)"]
```

Beware **enthalpy-entropy compensation**: tightening a contact often rigidifies
the complex, paying back in lost entropy, so $\Delta G$ moves less than $\Delta H$.

**Next:** the molecular forces behind recognition.
