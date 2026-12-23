# Single-mode vs multi-mode fiber

How many distinct light paths (**modes**) a fiber supports depends on the core
size and the index contrast, captured by the dimensionless **V-number**:

$$V = \frac{2\pi a}{\lambda}\,\mathrm{NA},$$

where $a$ is the core radius and $\lambda$ the wavelength. When $V < 2.405$ only
**one mode** propagates.

**Multi-mode fiber (MMF)** — big core ($\approx 50$–$62.5\,\mu$m). Many modes travel
at slightly different speeds, so a sharp input pulse arrives **smeared**
(*modal dispersion*). Cheap LEDs and connectors suffice, but reach is short — it
dominates short datacenter and building links ($\le$ a few hundred metres).

**Single-mode fiber (SMF)** — tiny core ($\approx 9\,\mu$m). Only one mode, so no
modal dispersion: this is the fiber for every long-haul, metro and access link.
It needs a laser source and tighter alignment.

```mermaid
flowchart LR
  subgraph MMF["multi-mode (large core)"]
    M1["mode 1 (fast)"]
    M2["mode 2 (slow)"]
  end
  subgraph SMF["single-mode (tiny core)"]
    S1["single mode"]
  end
  MMF -->|pulse spreads → short reach| OUT1["smeared pulse"]
  SMF -->|no modal spread → long reach| OUT2["clean pulse"]
```

The takeaway: **more modes = more spreading = less reach.** A bigger core is
easier to couple into but trades away the distance you can run.

**Next:** how strongly the glass itself attenuates light, and at which colours.
