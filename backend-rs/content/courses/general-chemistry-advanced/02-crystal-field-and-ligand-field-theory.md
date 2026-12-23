
# Crystal field and ligand field theory

**Crystal field theory (CFT)** explains the colour, magnetism and stability of
transition-metal complexes by how ligands split the five degenerate **d-orbitals**.
In an **octahedral** field the orbitals pointing at ligands ($e_g$:
$d_{z^2}, d_{x^2-y^2}$) rise in energy while the others ($t_{2g}$) fall, separated
by the **splitting parameter** $\Delta_o$.

```mermaid
flowchart LR
  D["5 degenerate d-orbitals"] --> EG["e_g (higher) d(z2), d(x2-y2)"]
  D --> T2G["t_2g (lower) d(xy), d(xz), d(yz)"]
  EG -.->|gap = Delta_o| T2G
```

The **spectrochemical series** ranks ligands by $\Delta_o$ they induce (I$^-$ <
... < CN$^-$, CO). A large $\Delta_o$ (strong field) forces a **low-spin**
configuration (electrons pair before occupying $e_g$); a small $\Delta_o$ gives
**high-spin**, set by whether $\Delta_o$ exceeds the pairing energy $P$.

Absorbed light of energy $\Delta_o$ sets the complex colour; the absorbed
wavelength is inversely related to the splitting:

```plot
{"title": "Absorption wavelength vs crystal-field splitting", "xLabel": "splitting Delta_o (arb.)", "yLabel": "absorbed wavelength (arb.)", "xRange": [1, 6], "yRange": [0, 6], "grid": true, "functions": [{"expr": "5/x", "label": "lambda ~ 1/Delta_o", "color": "#dc2626"}]}
```

**Ligand field theory** refines CFT with molecular-orbital covalency,
explaining $\pi$-donor/acceptor effects and the full spectrochemical ordering.

**Next:** metals bonded to carbon — organometallics and catalysis.
