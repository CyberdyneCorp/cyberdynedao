
# Pericyclic reactions and frontier orbitals

**Pericyclic** reactions proceed through a single cyclic, concerted transition
state with no intermediates: **cycloadditions** (the Diels–Alder [4+2]),
**electrocyclizations**, and **sigmatropic rearrangements** (Cope, Claisen).
Their stereochemistry is governed by orbital symmetry — the
**Woodward–Hoffmann rules** — best understood through **frontier molecular
orbital (FMO)** theory.

The key interaction is between the **HOMO** of one component and the **LUMO** of
the other; bonding requires their lobes to overlap with matching phase. For the
Diels–Alder, the diene's HOMO and the dienophile's LUMO combine suprafacially on
both partners — thermally allowed for $4n+2$ electrons. Photochemical excitation
promotes an electron, swapping HOMO/LUMO symmetry and reversing the selection
rules ($4n$ allowed thermally / forbidden photochemically and vice versa).

Reactivity rises as the HOMO–LUMO energy gap shrinks: electron-poor dienophiles
(lower LUMO) react faster with electron-rich dienes. Rate scales inversely with
that gap:

```plot
{"title": "Diels-Alder rate vs HOMO-LUMO gap", "xLabel": "HOMO-LUMO energy gap (relative)", "yLabel": "relative rate", "xRange": [1, 8], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1/x", "label": "rate ∝ 1/ΔE", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  D["Diene HOMO"] -->|"phase-matched overlap"| TS["Cyclic transition state"]
  P["Dienophile LUMO"] --> TS
  TS --> C["Cyclohexene ([4+2])"]
```

**Next:** the molecules of life.
