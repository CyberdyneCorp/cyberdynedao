
# The Ramachandran plot

Because the peptide unit is planar, a residue's local conformation is captured by
just two torsion angles: $\phi$ (rotation about N–C$_\alpha$) and $\psi$
(rotation about C$_\alpha$–C). G. N. Ramachandran asked which combinations are
sterically allowed — i.e., which do not clash atoms — and plotted them on a
$\phi$ vs $\psi$ map now called the **Ramachandran plot**.

Most $(\phi, \psi)$ pairs are forbidden by steric overlap. Allowed regions
cluster in three places: the **$\alpha$-helix** region (around $\phi \approx
-60^\circ, \psi \approx -45^\circ$), the broad **$\beta$-sheet** region (upper
left), and a small **left-handed helix** region populated mainly by glycine,
whose absent side chain frees it to occupy otherwise disallowed space. Proline,
with its ring locking $\phi$, is restricted to a narrow band.

```mermaid
flowchart LR
  PLANAR["Planar peptide unit"] --> PHIPSI["Two free angles: phi, psi"]
  PHIPSI --> RAMA["Ramachandran plot (phi vs psi)"]
  RAMA --> A["Alpha region"]
  RAMA --> B["Beta region"]
  RAMA --> L["Left-handed helix (mostly Gly)"]
```

The plot is a daily quality check: in a good experimental model, >90% of
non-glycine residues fall in the most-favoured regions. A schematic count of
residues at increasing distance from a favoured basin falls off sharply:

```plot
{"title": "Residue density vs distance from favoured basin", "xLabel": "distance in phi/psi space (deg)", "yLabel": "relative residue count", "xRange": [0, 6], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "exp(-0.7*x)", "label": "few residues in disallowed space", "color": "#16a34a"}]}
```

**Next:** tertiary and quaternary structure.
