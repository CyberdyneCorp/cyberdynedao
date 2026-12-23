
# The peptide bond and primary structure

A **peptide bond** forms by condensation: the carboxyl of one amino acid reacts
with the amino group of the next, releasing water and creating an amide
($-\mathrm{C(=O)-NH-}$) linkage. A chain of these is a **polypeptide**, and its
ordered sequence of residues — read N-terminus to C-terminus — is the
**primary structure**.

The peptide bond has partial double-bond character from resonance, so the six
atoms of the amide unit are **planar** and rotation about the C–N bond is
restricted. Conformational freedom is confined to the two backbone dihedral
angles, **phi** ($\phi$, around N–C$\alpha$) and **psi** ($\psi$, around
C$\alpha$–C). Steric clashes forbid most ($\phi$, $\psi$) combinations; the
allowed regions are mapped by the **Ramachandran plot**.

```mermaid
flowchart LR
  N["N-terminus"] --> R1["Res 1"] --> PB["peptide bond (planar amide)"]
  PB --> R2["Res 2"] --> RN["..."] --> C["C-terminus"]
```

Most peptide bonds adopt the *trans* configuration; *cis* is rare except before
proline. The proportion of *cis* X-Pro bonds rises modestly with chain context,
but *trans* dominates overwhelmingly:

```plot
{"title": "Backbone bond population (illustrative)", "xLabel": "relative steric strain", "yLabel": "fraction trans", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(5-x)))", "label": "fraction trans", "color": "#2563eb"}]}
```

**Next:** the regular folding patterns of secondary structure.
