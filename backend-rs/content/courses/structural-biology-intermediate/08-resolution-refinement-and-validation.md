
# Resolution, refinement and validation

**Resolution** (in ångströms) states the finest detail an experimental map
distinguishes — *smaller is better*. At ~3.5 Å you see the backbone and bulky
side chains; at ~2 Å individual atoms and water molecules; below ~1.2 Å,
hydrogen positions. The model is improved by **refinement**: adjusting atomic
coordinates and B-factors to best match the data while obeying stereochemical
restraints (bond lengths, angles, Ramachandran).

Fit to data is tracked by the **R-factor** and the cross-validated **$R_{free}$**
(computed on a held-out subset of reflections to detect overfitting); a good
structure keeps $R_{free}$ low and close to $R_{work}$. Geometry is checked with
the Ramachandran plot, clash scores and rotamer outliers (e.g. via MolProbity).
For cryo-EM, resolution is estimated from the **Fourier Shell Correlation (FSC)**
between two independently processed half-maps, with the 0.143 threshold as the
reported figure.

```mermaid
flowchart TB
  MAP["Experimental map"] --> BUILD["Build atomic model"]
  BUILD --> REFINE["Refine: coordinates, B-factors, restraints"]
  REFINE --> RWORK["R-work / R-free vs data"]
  REFINE --> GEOM["Geometry: Ramachandran, clashes, rotamers"]
  REFINE --> FSC["Cryo-EM: FSC half-maps (0.143)"]
  RWORK --> DEPO["Deposit validated model (PDB)"]
  GEOM --> DEPO
  FSC --> DEPO
```

The number of observed reflections — and so the information available per
atom — grows steeply as resolution improves (the count scales with the inverse
cube of resolution):

```plot
{"title": "Reflections available vs resolution", "xLabel": "resolution (Angstrom, lower = better)", "yLabel": "relative reflection count", "xRange": [1, 4], "yRange": [0, 12], "grid": true, "functions": [{"expr": "8/(x^2)", "label": "more data at higher resolution", "color": "#dc2626"}]}
```

**Next:** check your understanding of the core methods.
