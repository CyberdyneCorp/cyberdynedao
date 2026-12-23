
# Barostats & periodic boundary conditions

To reach NPT we also control **pressure**, computed from the **virial**:

$$P = \frac{N k_B T}{V} + \frac{1}{3V}\left\langle \sum_{i<j} \mathbf{r}_{ij}\cdot\mathbf{F}_{ij}\right\rangle.$$

A **barostat** rescales the box volume (and atomic coordinates) to drive $P$ to
target. **Berendsen** pressure coupling relaxes weakly; **Parrinello–Rahman** and
**Monte Carlo (MC) barostats** give correct NPT fluctuations and allow the box
shape to change.

To avoid surfaces, MD uses **periodic boundary conditions (PBC)**: the simulation
box is tiled infinitely, and an atom leaving one face re-enters the opposite
face. Forces use the **minimum-image convention** — each atom interacts with the
nearest periodic copy of every other atom. The cutoff must be below half the box
length so no atom sees two images of the same neighbour.

The error in the minimum-image scheme stays controlled only while the cutoff is
below half the box edge:

```plot
{"title": "Cutoff constraint under the minimum-image convention", "xLabel": "cutoff / box length", "yLabel": "self-interaction error (relative)", "xRange": [0, 0.9], "yRange": [0, 5], "grid": true, "functions": [{"expr": "0.1/(0.5-x)", "label": "error blows up as cutoff -> L/2", "color": "#dc2626"}]}
```

```mermaid
flowchart LR
  BOX["Central box"] --> IMG["Tile periodic images"]
  IMG --> MIN["Minimum-image: nearest copy"]
  MIN --> CUT["Cutoff < L/2"]
  BOX --> VOL["Barostat rescales V to set P"]
```

**Next:** long-range electrostatics with Particle-Mesh Ewald.
