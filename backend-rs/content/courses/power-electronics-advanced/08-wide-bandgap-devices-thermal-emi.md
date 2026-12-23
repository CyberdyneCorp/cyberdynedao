# Wide-bandgap devices, thermal & EMI

## Wide-bandgap: SiC and GaN

Silicon has ruled, but **silicon carbide (SiC)** and **gallium nitride (GaN)**
change the game. Their wider bandgap means they block more voltage in less
material and switch far faster:

- **lower losses** (conduction and switching),
- **higher switching frequency** -> much smaller magnetics and capacitors,
- **higher temperature** operation.

SiC dominates high-voltage/high-power (EV traction inverters, solar, grid); GaN
dominates lower-voltage high-frequency (fast chargers, data-center supplies).
They're why a modern laptop charger is a quarter the size of a decade ago.

## Thermal management - the real limit

Losses become **heat**, and a device dies if its **junction temperature**
exceeds its rating. Heat flows through a chain of **thermal resistances** (in
$^\circ$C/W), exactly like Ohm's law for heat:

$$T_{junction} = T_{ambient} + P_{loss}\,(R_{th,jc} + R_{th,cs} + R_{th,sa}).$$

Junction-to-case, case-to-sink (the thermal paste), sink-to-ambient (the
heatsink). Sizing the heatsink to keep $T_j$ safe is a core power-electronics
task - and often the thing that limits how much power a converter can deliver.

## EMI

Fast switching ($dv/dt$, $di/dt$) radiates and conducts **electromagnetic
interference**. Designs must pass EMI standards (CISPR/FCC) with **input
filters**, careful layout (minimise switching-loop area), shielding, and
sometimes slowing the edges (trading switching loss for less EMI). Wide-bandgap's
faster edges make EMI harder, not easier.

```matlab
Ploss = 25; Rth = 1.5; Tamb = 40;
Tj = Tamb + Ploss*Rth;          % junction temperature -> 77.5 C
```

```python
Ploss, Rth, Tamb = 25, 1.5, 40
Tj = Tamb + Ploss*Rth           # junction temperature
```

> **Practical insight:** in power electronics, **heat and EMI** usually decide
> what's buildable, not the schematic. Budget the thermal path early, and treat
> layout and filtering as first-class design - not an afterthought.

**Next:** build a sinusoidal-PWM inverter waveform.
