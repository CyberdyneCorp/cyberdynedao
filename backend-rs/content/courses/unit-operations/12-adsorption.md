# Adsorption

**Adsorption** captures molecules from a fluid onto the surface of a
**solid adsorbent** - activated carbon, zeolite, silica gel, alumina. It
is how plants remove trace impurities, dry gases, recover solvents and
purify products down to parts per million, where distillation would be
uneconomic.

The capacity of an adsorbent at equilibrium is described by an
**isotherm** - the loading q on the solid versus the concentration or
pressure in the fluid. Two common forms:

- **Langmuir** - assumes a fixed number of sites, so loading saturates:
  q = q_max * K * C / (1 + K * C).
- **Freundlich** - an empirical power law: q = K * C^(1/n), good for
  heterogeneous surfaces at moderate concentration.

In practice adsorption runs in a **packed bed**. Feed enters and the front
of the bed loads up first; a **mass-transfer zone** moves down the bed
until the outlet concentration rises - **breakthrough**. You stop before
that and **regenerate** the bed (heat it, drop the pressure, or purge it),
so beds run in a swing cycle: one adsorbing while another regenerates.

A worked bed-capacity estimate:

```text
Adsorbent: 500 kg of carbon, equilibrium loading q = 0.18 kg VOC/kg carbon
Feed: air with 0.004 kg VOC per m3, flow 0.5 m3/s

Total capacity to breakthrough (assume full use of equilibrium loading):
  M = 500 * 0.18 = 90 kg VOC

VOC fed per second:
  m_dot = 0.5 * 0.004 = 0.002 kg/s

Ideal time to breakthrough:
  t = M / m_dot = 90 / 0.002 = 45000 s = 12.5 h

Real beds break through earlier because of the mass-transfer zone; a
usable-capacity factor of about 0.6 to 0.7 is applied, so plan to switch
beds near 8 to 9 hours.
```

```mermaid
graph LR
    FEED["Feed with impurity"] --> BED["Packed adsorbent bed"]
    BED --> ZONE["Mass transfer zone moves down"]
    ZONE --> CLEAN["Purified outlet"]
    ZONE --> BT["Breakthrough detected"]
    BT --> REGEN["Regenerate by heat or purge"]
    REGEN --> BED
```

Remember: adsorbent capacity follows an isotherm (Langmuir saturates,
Freundlich is a power law), packed beds run to breakthrough then
regenerate, and real usable capacity is a fraction of the equilibrium
loading because of the mass-transfer zone.
