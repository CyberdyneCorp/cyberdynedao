# Short-channel effects & scaling

For decades the industry shrank the MOSFET on a schedule -- **Moore's law**:
transistor count per chip roughly doubling every ~2 years. The physics that makes
shrinking *useful*, and the physics that fights it, are this lesson.

## Dennard scaling -- the golden age

The original recipe (Dennard, 1974): scale every dimension and the voltage by the
same factor $1/\kappa$. Then per-transistor delay, power, and area all fall
together -- more transistors, faster, at constant power **density**. A transistor
count doubling every two years looks like this:

```plot
{"title": "Moore's law: transistor count doubles every ~2 years (log scale)", "xLabel": "years from start", "yLabel": "log10 transistors", "xRange": [0, 30], "yRange": [3, 11], "grid": true, "functions": [{"expr": "3 + x*0.1505", "label": "log10(count): doubling / 2 yr"}]}
```

## Why scaling got hard

Below ~1 V and ~100 nm, the clean picture breaks:

- **Velocity saturation** -- carriers hit their ~$10^7$ cm/s ceiling, so $I_D$ grows
  only **linearly** (not quadratically) with overdrive, and gets longer-channel-like.
- **DIBL (drain-induced barrier lowering)** -- in a short channel the drain field
  reaches across and lowers the source barrier, so $V_{th}$ **drops** as $V_{DS}$
  rises (the gate loses some control).
- **Subthreshold leakage** -- below threshold $I_D$ falls *exponentially*, not to
  zero, set by the **subthreshold swing** $S$ (mV/decade). Lower $V_{th}$ for speed
  means **exponentially more** off-state leakage. Slide the swing:

```plot
{"title": "Subthreshold current: Id falls exponentially below Vth (slide swing S)", "xLabel": "gate voltage Vgs (V), Vth = 0.4", "yLabel": "log10 Id (arb)", "xRange": [0, 0.4], "yRange": [-9, 0], "grid": true, "controls": [{"name": "S", "range": [60, 120], "value": 90, "label": "subthreshold swing S (mV/decade)"}], "functions": [{"expr": "(x - 0.4)*1000/S", "label": "log10 Id = (Vgs - Vth)/S"}]}
```

The **60 mV/decade** floor (at room temperature) is a thermodynamic limit for a
classical MOSFET -- the reason supply voltage stopped scaling and power density
plateaued (the "power wall").

## How the industry kept going

When Dennard scaling stalled (~2005), invention took over:

- **Strained silicon** and **high-k/metal-gate** (replace SiO2 with HfO2 to cut gate
  leakage while keeping capacitance).
- **3D transistors** -- **FinFET**, then **gate-all-around (GAA) nanosheets** -- wrap
  the gate around the channel for far better electrostatic control of leakage.
- **Multi-core, then specialised accelerators** -- architecture instead of frequency.

```mermaid
flowchart LR
  PLANAR["planar MOSFET"] --> FINFET["FinFET (3D fin)"]
  FINFET --> GAA["gate-all-around nanosheet"]
  GAA --> NEXT["CFET / stacked devices"]
```

## Real-world hook

Every "5 nm" or "3 nm" process node, every leakage-vs-speed trade in a phone SoC's
power management, and every data-center power bill is governed by this lesson.

```matlab
S = 90; Vth = 0.4; Vgs = 0.2;        % subthreshold swing (mV/dec)
logId = (Vgs - Vth)*1000/S;          % decades below the on-current
Ioff_ratio = 10^logId;               % off/on current ratio
```

```python
S, Vth, Vgs = 90, 0.4, 0.2
logId = (Vgs - Vth)*1000/S           # decades below on-current
Ioff_ratio = 10**logId               # off/on current ratio
```

**Next:** the other extreme -- high power and wide bandgaps.
