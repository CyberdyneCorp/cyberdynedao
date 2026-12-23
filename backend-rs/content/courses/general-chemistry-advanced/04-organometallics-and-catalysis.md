
# Organometallics and catalysis

**Organometallic** chemistry studies metal–carbon bonds and the catalytic cycles
they enable. Stability often tracks the **18-electron rule**: a filled valence
shell (counting metal d-electrons plus ligand donations) is especially robust.

Elementary steps assemble into catalytic cycles:

```mermaid
flowchart LR
  M["active metal complex"] -->|oxidative addition| A["M(substrate)"]
  A -->|migratory insertion| B["M(intermediate)"]
  B -->|reductive elimination| P["product + regenerated M"]
  P --> M
```

Key steps are **oxidative addition**, **migratory insertion**, **transmetalation**
and **reductive elimination**. They power industrial and Nobel-winning chemistry:
**hydroformylation** (Rh/Co), Ziegler–Natta and metallocene **olefin
polymerisation**, and Pd cross-couplings (**Suzuki, Heck, Negishi**) for C–C bond
formation in pharma.

Catalysts increase **turnover frequency (TOF)** and total **turnover number
(TON)**. Like enzymes, many show Michaelis–Menten–type saturation as substrate
rises, since the active sites become rate-limited:

```plot
{"title": "Catalytic rate saturating with substrate (TOF)", "xLabel": "substrate concentration (arb.)", "yLabel": "turnover frequency", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturation kinetics", "color": "#16a34a"}]}
```

Homogeneous catalysts offer selectivity; heterogeneous ones offer easy
separation. Computational screening now guides ligand design.

**Next:** chemistry of extended solids and materials.
