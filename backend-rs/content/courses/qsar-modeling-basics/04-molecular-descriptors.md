
# Molecular descriptors

A **descriptor** is a number computed from a molecule that captures some aspect
of its structure. Descriptors are the *independent variables* of QSAR, and the
classic Hansch scheme groups them into three physicochemical families:

- **Lipophilic (hydrophobic):** logP, the Hansch $\pi$ substituent constant.
  Governs membrane crossing and hydrophobic binding.
- **Electronic:** Hammett $\sigma$ constants, partial charges, dipole moment,
  HOMO/LUMO energies. Govern reactivity and electrostatic interactions.
- **Steric:** Taft $E_s$, molar refractivity (MR), molecular volume. Govern
  shape complementarity and fit in the binding pocket.

Beyond these, **2D topological** descriptors (connectivity indices, the number
of rotatable bonds, topological polar surface area) and **structural keys /
fingerprints** (e.g. ECFP/Morgan, MACCS) encode substructure presence. Modern
toolkits — RDKit, Mordred, PaDEL, DRAGON — compute thousands.

Descriptor count grows quickly with structural complexity, so feature selection
matters:

```plot
{"title": "Available descriptors grow with structural complexity", "xLabel": "structural complexity", "yLabel": "descriptor count (x100)", "xRange": [0, 10], "yRange": [0, 21], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "descriptor count", "color": "#dc2626"}]}
```

```mermaid
flowchart TB
  DESC["Descriptors"] --> LIP["Lipophilic: logP, pi"]
  DESC --> ELE["Electronic: sigma, charges, HOMO/LUMO"]
  DESC --> STE["Steric: MR, volume, Es"]
  DESC --> TOP["Topological: TPSA, connectivity"]
  DESC --> FP["Fingerprints: ECFP, MACCS"]
```

**Next:** the SAR concept and what makes structure and activity track together.
