# Power & wide-bandgap devices

Logic shrinks toward zero volts; **power electronics** goes the other way --
hundreds to thousands of volts, tens to hundreds of amps. Different physics
dominates, and a new class of materials is taking over.

## What a power device must do

A power switch wants to be a perfect switch: zero drop when on, zero current when
off, instant transitions, and able to hold off a high voltage. Real silicon trades
these off:

- A **power MOSFET** -- low on-resistance $R_{DS(on)}$, fast, but $R_{DS(on)}$ rises
  steeply with rated voltage in silicon (the "silicon limit").
- The **IGBT (insulated-gate bipolar transistor)** -- a MOSFET gate driving a BJT
  output. It gets the easy voltage drive of a MOSFET **and** the low conduction drop
  of a bipolar at high current -- the workhorse of motor drives, trains, and welders
  from ~600 V to several kV.

```mermaid
flowchart LR
  GATE["MOS gate (easy voltage drive)"] --> IGBT["IGBT"]
  IGBT --> OUT["bipolar output (low Vce drop, high current)"]
```

## The breakdown / on-resistance trade-off

Holding off high voltage needs a thick, lightly-doped **drift region** -- which
adds resistance. The on-resistance of a unipolar device scales roughly as the
**square (or worse) of the rated voltage**:

```plot
{"title": "Specific on-resistance vs rated voltage (lower is better)", "xLabel": "rated breakdown voltage (relative)", "yLabel": "relative Ron-area", "xRange": [1, 10], "yRange": [0, 60], "grid": true, "controls": [{"name": "Ecrit", "range": [1, 10], "value": 1, "label": "critical field (x vs silicon)"}], "functions": [{"expr": "x*x/(Ecrit*Ecrit)", "label": "Ron ~ V^2 / Ecrit^2"}]}
```

## Wide-bandgap: SiC and GaN

The breakthrough is materials with a **bigger bandgap**, and so a **higher critical
breakdown field** $E_{crit}$ (~10x silicon). A higher $E_{crit}$ lets the drift
region be **thinner and more heavily doped** for the same voltage -- collapsing
$R_{DS(on)}$:

| Material | $E_g$ (eV) | Strength |
|----------|-----------|----------|
| Silicon | 1.12 | cheap, mature |
| **SiC** (silicon carbide) | 3.26 | high voltage, high temperature, rugged |
| **GaN** (gallium nitride) | 3.4 | very fast, high frequency, compact |

Wider gap also means **lower intrinsic carrier concentration**, so devices keep
working at **higher temperature** (less leakage) -- crucial under the hood of a car
or in a satellite.

## Real-world hook

- **SiC** -- electric-vehicle traction inverters (Tesla, etc.), solar inverters,
  grid converters. Smaller, cooler, more efficient than silicon IGBTs.
- **GaN** -- the tiny, cool phone "fast chargers," data-center power, RF power
  amplifiers in 5G base stations and radar.
- **IGBTs** -- still king for the very highest power (rail traction, HVDC, industrial
  drives).

```matlab
Eg_si = 1.12; Eg_sic = 3.26;
Ecrit_ratio = (Eg_sic/Eg_si)^2;      % SiC critical field ~ Eg^2-ish higher
Ron_improvement = Ecrit_ratio^2;     % Ron drops ~ Ecrit^2
```

```python
Eg_si, Eg_sic = 1.12, 3.26
Ecrit_ratio = (Eg_sic/Eg_si)**2      # critical field gain
Ron_improvement = Ecrit_ratio**2     # Ron drops ~ Ecrit^2
```

**Next:** how any of these get built -- IC fabrication.
