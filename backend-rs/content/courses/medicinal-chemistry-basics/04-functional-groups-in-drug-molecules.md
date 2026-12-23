
# Functional groups in drug molecules

A drug's **functional groups** decide how it binds, how it dissolves, and how it
is metabolized. Recurring motifs and their roles:

- **Amines** (basic): protonate at physiological pH, forming salt bridges with
  acidic residues (Asp/Glu); they also improve solubility as salts.
- **Carboxylic acids** (acidic): ionize to carboxylate, anchoring to basic
  residues but limiting passive permeability.
- **Amides**: the backbone of peptides and countless drugs; planar, H-bond donor
  and acceptor, metabolically stable.
- **Aromatic and heteroaromatic rings** (pyridine, imidazole, indole): rigid
  scaffolds providing π-stacking and shape complementarity.
- **Halogens** (F, Cl): tune lipophilicity, block metabolism, and make
  **halogen bonds**; fluorine is the medicinal chemist's favourite "magic" atom.

Ionizable groups make a drug's charge depend on pH (covered next with pKa). For a
weak base, the **fraction protonated** rises sharply as pH falls below its pKa,
following a sigmoid that governs both solubility and absorption:

```plot
{"title": "Fraction protonated of a weak base (pKa ~ 8)", "xLabel": "pH", "yLabel": "fraction ionized (BH+)", "xRange": [4, 12], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1/(1+exp((x-8)))", "label": "BH+ fraction", "color": "#16a34a"}]}
```

```mermaid
flowchart TB
  FG["Drug functional groups"] --> B["Amine (basic): salt bridges, salts"]
  FG --> A["Carboxylic acid: anchors, lowers permeability"]
  FG --> AM["Amide: H-bonds, stable backbone"]
  FG --> AR["(Hetero)aromatics: pi-stacking, rigidity"]
  FG --> HAL["Halogens: tune logP, block metabolism"]
```

**Next:** how physicochemical properties shape a drug's fate.
