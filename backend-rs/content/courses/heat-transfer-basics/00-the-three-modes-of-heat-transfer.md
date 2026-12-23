
# The three modes of heat transfer

Heat is energy in transit driven by a **temperature difference**, always flowing
from hot to cold (second law of thermodynamics). There are exactly three modes:

- **Conduction** — energy diffuses through a solid or stationary fluid by
  molecular vibration and free-electron drift; no bulk motion.
- **Convection** — heat carried by a moving fluid; combines conduction at the
  wall with advection by the flow.
- **Radiation** — energy emitted as electromagnetic waves; needs no medium and
  works across a vacuum.

A single device often mixes all three. A finned CPU heat sink conducts heat from
the die through the base, convects it into the air stream, and radiates a little
to the case.

```mermaid
flowchart LR
  HOT["Hot body / source"] -->|conduction| SOLID["Solid wall"]
  SOLID -->|convection| FLUID["Moving fluid (air, water)"]
  HOT -->|radiation| SURF["Cooler surfaces (no medium needed)"]
  FLUID --> AMB["Ambient / sink"]
```

The rate of heat transfer is called the **heat rate** $q$ (watts, W); per unit
area it is the **heat flux** $q'' = q/A$ (W/m²). Each mode has its own rate law,
which the next lessons develop. Roughly, conduction and convection scale with the
temperature difference $\Delta T$, while radiation scales with the difference of
the fourth powers of absolute temperature.

**Next:** Fourier's law — the rate law for conduction.
