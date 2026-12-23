# Deformation and DEM generation

Once you have an unwrapped interferometric phase, two products fall out
depending on what dominates the phase.

**DEM generation** uses the **topographic** term. With two passes
separated by a **perpendicular baseline** `B_perp` (or two antennas at
once, as on the SRTM mission), phase maps to terrain height. The height
that produces one full fringe (2 pi) is the **ambiguity height**:

```text
h_amb = (lambda * R * sin(theta_i)) / (2 * B_perp)

lambda = wavelength, R = slant range, theta_i = incidence angle.
Larger B_perp  ->  smaller h_amb  ->  more sensitive to topography.
So DEM interferometry WANTS a large baseline.
```

**Deformation mapping** uses the **displacement** term. If you remove
topography (using an existing DEM) and flat-Earth, the residual is
**differential InSAR (DInSAR)** and each fringe is half a wavelength of
motion **along the line of sight (LOS)**:

```text
One 2*pi fringe  =  lambda / 2  of LOS displacement.

Sentinel-1 C-band, lambda = 5.6 cm:
  one fringe  =  2.8 cm of LOS motion.

LOS is not vertical - project it:
  d_LOS = d_vertical * cos(theta_i) - d_horizontal(...) * sin(theta_i)
```

This is how a single earthquake interferogram reveals centimetres of
crustal slip as a bullseye of fringes, or how a city subsiding over an
aquifer shows a slow phase gradient. Note the LOS caveat: InSAR measures
motion **toward or away from the satellite**, not pure vertical - combine
ascending and descending passes to separate vertical and east-west
components.

```mermaid
graph TD
    UNW["Unwrapped phase"] --> TOPO["Topographic term"]
    UNW --> DEFO["Deformation term"]
    TOPO --> BASE["Large baseline sensitive"]
    BASE --> DEM["Digital elevation model"]
    DEFO --> DIN["Remove DEM and flat Earth"]
    DIN --> LOS["Line of sight displacement"]
    LOS --> COMB["Combine ascending and descending"]
    COMB --> VERT["Vertical and east west motion"]
```

Remember: large baseline plus the topographic phase gives a DEM; removing
topography leaves deformation, where each fringe is lambda/2 of
line-of-sight motion - so ascending and descending passes are combined to
recover true 3D-ish displacement.
