
# Bottom-up proteomics & tryptic digestion

Intact proteins are large, heterogeneous and hard to ionize and fragment
cleanly. The dominant strategy, **bottom-up** (shotgun) proteomics, digests
proteins into peptides first, identifies the peptides by MS, then infers the
parent proteins computationally.

```mermaid
flowchart LR
  A["Protein mixture"] --> B["Reduce + alkylate cysteines"]
  B --> C["Trypsin digestion"]
  C --> D["Peptides"]
  D --> E["LC-MS/MS"]
  E --> F["Peptide IDs -> protein inference"]
```

The standard protease is **trypsin**, which cleaves the peptide bond on the
C-terminal side of lysine (K) and arginine (R), except when followed by proline.
This is ideal: it produces peptides of tractable length (≈7–20 residues) that
each end in a basic residue, so they ionize well and fragment predictably.
Before digestion, disulfide bonds are **reduced** (e.g. with DTT) and free
cysteines **alkylated** (with iodoacetamide) to prevent re-bridging.

A protein of length $L$ has on average about $L/(K+R\text{ frequency})$ cleavage
sites; missed cleavages happen, so search software allows 1–2. The trade-off:
top-down proteomics keeps proteins intact and preserves proteoform information,
but bottom-up wins on sensitivity, depth and throughput — which is why it
dominates.

**Next:** getting peptides into the gas phase with soft ionization.
