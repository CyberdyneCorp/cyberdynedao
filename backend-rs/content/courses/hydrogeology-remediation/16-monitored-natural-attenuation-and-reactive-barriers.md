# Monitored natural attenuation and reactive barriers

Not every cleanup needs pumps and blowers. Two **passive** approaches let
natural processes or a stationary treatment zone do the work with minimal
energy - but only where they genuinely protect receptors.

**Monitored natural attenuation (MNA)** relies on the physical, chemical and
biological processes that already shrink a plume: biodegradation (usually the
dominant, destructive one), dispersion, dilution, sorption, and abiotic
reactions. It is not "do nothing" - it demands **evidence** that attenuation
is real and sustained, plus a long-term monitoring network to confirm the
plume is stable or shrinking and not reaching receptors. Regulators expect
**three lines of evidence**:

1. Historical concentration trends showing the plume is stable or declining.
2. Geochemical indicators of active degradation (falling electron acceptors,
   rising byproducts - e.g. depleted oxygen and nitrate, elevated CO2,
   for chlorinated solvents the daughter products ethene and chloride).
3. Optional microbial or laboratory data confirming the degraders are present
   and active.

```text
Is MNA fast enough? Compare plume travel to degradation.
    plume front advances at  v/R  (retarded seepage velocity)
    concentration decays as   C(x) = C0 * exp(-k * x / (v/R))

Worked screen:
    v/R = 0.15 m/day,  first-order k = 0.0015 /day
    distance to receptor well = 120 m
    exponent = -k * x / (v/R) = -0.0015 * 120 / 0.15 = -1.2
    C/C0 = exp(-1.2) = 0.30
So 70 percent is removed before the plume reaches the well - MNA may
suffice only if the arriving 30 percent is below the cleanup standard.
```

**Permeable reactive barriers (PRBs)** are the passive counterpart to
pump-and-treat. Instead of pumping water to a treatment plant, you install a
stationary, permeable wall of reactive media **across the flow path**;
groundwater flows through it under its own natural gradient and is treated in
place. The media are chosen for the contaminant:

- **Zero-valent iron (ZVI)** - reductively dechlorinates TCE/PCE and reduces
  chromium and some other metals; the classic PRB fill.
- **Granular activated carbon** - adsorbs organics.
- **Limestone or apatite** - raises pH and precipitates or immobilizes metals.
- **Organic mulch / compost** - stimulates biological reduction.

Because there are no pumps, energy and operating costs are low; the main
risks are the barrier **clogging** or losing reactivity over time, and it
only treats water that actually flows through it, so placement and keying
into an aquitard matter.

```mermaid
graph LR
    PLUME["Plume moves under natural gradient"] --> WALL["Permeable reactive barrier"]
    WALL --> ZVI["Zero valent iron treats water"]
    ZVI --> CLEAN["Clean water downgradient"]
    SEP["Separate approach"] --> MNA["Monitored natural attenuation"]
    MNA --> MON["Long term monitoring network"]
    MON --> STABLE["Confirm plume stable or shrinking"]
```

Remember: MNA lets proven natural degradation finish the job under
monitoring and lines of evidence; a PRB is a passive in-place wall the water
cleans itself in - low energy, but both must be verified to protect receptors.
