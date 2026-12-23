
# Forces that stabilise the fold

Folding is governed by a balance of weak interactions. The dominant driving
force in water is the **hydrophobic effect**: nonpolar side chains bury
themselves in the core to minimise the ordering of surrounding water, increasing
entropy of the system overall. Around this core, **hydrogen bonds** (especially
in secondary structure), **van der Waals** contacts, and **electrostatic
(salt-bridge)** interactions fine-tune the structure.

The net stability is a small difference between large opposing terms,
$\Delta G_{fold} = \Delta H - T\Delta S$, typically only 5–15 kcal/mol — about
the energy of a few hydrogen bonds. This marginal stability lets proteins be
both stable and flexible.

```mermaid
flowchart LR
  HYD["Hydrophobic effect"] --> STAB["Net stability"]
  HB["Hydrogen bonds"] --> STAB
  VDW["van der Waals"] --> STAB
  ELEC["Salt bridges"] --> STAB
  STAB --> NATIVE["Marginally stable native fold"]
```

Thermal denaturation often follows a sharp two-state (folded/unfolded)
transition. The folded fraction versus temperature looks sigmoidal, with a
midpoint melting temperature $T_m$:

```plot
{"title": "Two-state thermal denaturation", "xLabel": "temperature (arb.)", "yLabel": "fraction unfolded", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "fraction unfolded", "color": "#dc2626"}]}
```

**Next:** how structures are measured experimentally.
