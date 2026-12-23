# Interferometry (InSAR) and the phase

Here is where SAR becomes extraordinary. Each SLC pixel has a **phase**
that encodes the two-way distance to the target in fractions of a
wavelength. A single phase is meaningless (it wraps every half
wavelength), but the **difference** between two co-registered SLCs of the
same area is rich with information. That difference image is an
**interferogram**.

Form it by multiplying the first image by the complex conjugate of the
second - the amplitudes multiply and the phases subtract:

```python
import numpy as np

# master and slave are co-registered complex SLC arrays
interferogram = master * np.conj(slave)
int_phase = np.angle(interferogram)     # wrapped phase in (-pi, pi]
coherence = (np.abs(np.mean(master * np.conj(slave))) /
             np.sqrt(np.mean(np.abs(master)**2) *
                     np.mean(np.abs(slave)**2)))   # 0..1 quality
```

The interferometric phase is a **sum of contributions**:

```text
phi_int = phi_flat + phi_topo + phi_defo + phi_atmos + phi_noise

phi_flat  - flat-Earth (reference ellipsoid) phase ramp
phi_topo  - terrain height (depends on the perpendicular baseline B_perp)
phi_defo  - ground movement between the two passes
phi_atmos - differing atmospheric delay on each date
phi_noise - decorrelation noise
```

The observed phase is **wrapped** into `(-pi, pi]`, producing the coloured
**fringes** of an interferogram - each full colour cycle is one wavelength
step of change. **Phase unwrapping** restores the continuous field by
counting the whole cycles between pixels.

Two conditions make an interferogram usable:

- **Coherence** - the pixel must scatter similarly on both dates. Water,
  dense vegetation and long time gaps **decorrelate** (coherence toward 0);
  rock, cities and bare ground stay coherent (toward 1).
- **Small baselines** - the two orbits must be close (small perpendicular
  baseline) or topographic sensitivity and geometric decorrelation grow.

```mermaid
graph TD
    M["Master SLC"] --> CONJ["Multiply by conjugate slave"]
    S["Slave SLC"] --> CONJ
    CONJ --> IFG["Interferogram wrapped phase"]
    IFG --> COH["Coherence quality map"]
    IFG --> FLAT["Remove flat Earth phase"]
    FLAT --> UNW["Phase unwrapping"]
    UNW --> USE["Height or deformation"]
```

Remember: an interferogram is the phase difference of two SLCs; its
fringes mix topography, motion and atmosphere, and only coherent,
small-baseline pairs give a clean, unwrappable signal.
