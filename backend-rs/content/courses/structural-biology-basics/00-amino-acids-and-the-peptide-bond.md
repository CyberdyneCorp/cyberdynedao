
# Amino acids and the peptide bond

Proteins are linear polymers of **amino acids**. Each of the 20 standard amino
acids shares a common backbone — a central $\alpha$-carbon bearing an amino
group ($-\mathrm{NH_3^+}$), a carboxyl group ($-\mathrm{COO^-}$) and a hydrogen —
and differs only in its **side chain (R group)**. Side chains range from a single
hydrogen (glycine) to large aromatic rings (tryptophan), and are classified as
nonpolar, polar, acidic or basic. These chemical personalities decide how a
chain will fold.

Amino acids link by a **peptide bond**: the carboxyl of one reacts with the
amino group of the next, releasing water (a condensation reaction). The result
is an amide C–N bond with **partial double-bond character** from resonance,
which makes the six atoms of the peptide unit roughly **planar** and usually
*trans*. Rotation is therefore restricted to the bonds flanking each
$\alpha$-carbon — the $\phi$ (phi) and $\psi$ (psi) torsion angles.

```mermaid
flowchart LR
  AA1["Amino acid 1"] -->|condensation, -H2O| PB["Peptide bond (planar amide)"]
  AA2["Amino acid 2"] --> PB
  PB --> POLY["Polypeptide backbone"]
  POLY --> PHIPSI["Conformation set by phi / psi angles"]
```

By convention the chain has direction, read from the free amino (**N-terminus**)
to the free carboxyl (**C-terminus**). A short curve of side-chain bulk versus
flexibility loss illustrates why small residues like glycine permit more backbone
freedom:

```plot
{"title": "Backbone flexibility vs side-chain size", "xLabel": "side-chain volume (relative)", "yLabel": "allowed conformations (relative)", "xRange": [0, 6], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "fewer conformations as R grows", "color": "#2563eb"}]}
```

**Next:** how the backbone folds into helices and sheets.
