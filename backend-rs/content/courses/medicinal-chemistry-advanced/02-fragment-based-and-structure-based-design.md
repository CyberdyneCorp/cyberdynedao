
# Fragment-based and structure-based design

**Structure-based drug design (SBDD)** uses an experimental 3D structure of the
target — from **X-ray crystallography, cryo-EM or NMR** — to design ligands that
complement the binding pocket. With the pocket in hand, chemists place H-bonds,
fill hydrophobic subpockets and avoid steric clashes rationally, often guided by
**molecular docking**.

**Fragment-based drug discovery (FBDD)** starts even smaller. Very small,
low-affinity fragments (the "**Rule of Three**": MW ≤ 300, ≤ 3 H-bond
donors/acceptors, cLogP ≤ 3) are screened by sensitive biophysics — **SPR**,
**thermal shift**, **ligand-observed NMR** or X-ray. Hits bind weakly
(mM–μM) but with high **ligand efficiency**; they are then **grown**, **linked**,
or **merged** into potent leads while *defending* LE.

Because fragments sample chemical space far more efficiently per compound, a small
fragment library covers a target's pharmacophore space that would need an
enormous HTS deck. The expected number of distinct binding motifs found rises
steeply, then saturates, with library size:

```plot
{"title": "Pharmacophore coverage vs fragment library size", "xLabel": "fragments screened (relative)", "yLabel": "binding motifs found", "xRange": [0, 12], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "1-exp(-0.4*x)", "label": "coverage", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  STR["Target structure (X-ray/cryo-EM/NMR)"] --> DOCK["Docking & SBDD"]
  FRAG["Fragment screen (SPR/NMR/X-ray)"] --> HIT["Weak, high-LE fragments"]
  HIT -->|"grow / link / merge"| LEAD["Potent lead"]
  DOCK --> LEAD
```

**Next:** choosing and shaping the molecular scaffold.
