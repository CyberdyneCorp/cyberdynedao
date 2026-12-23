# The per-unit system & phasors

A real grid spans 765 kV transmission down to 230 V outlets, with transformers
everywhere. Tracking volts and amps across all those levels is a bookkeeping
nightmare. Power engineers normalize everything to a **per-unit** value:

$$\text{value in per-unit} = \frac{\text{actual value}}{\text{base value}}.$$

You pick a **base power** $S_{base}$ (e.g. 100 MVA) and a **base voltage** for
each zone; the base impedance and current follow:

$$Z_{base} = \frac{V_{base}^2}{S_{base}}, \qquad I_{base} = \frac{S_{base}}{\sqrt{3}\,V_{base}}.$$

## Why per-unit is wonderful

- A transformer's per-unit impedance is the **same** on both sides, so
  transformers practically vanish from the math (no turns-ratio juggling).
- Values cluster near 1.0, so a "0.95 pu" voltage instantly reads as "5% low".
- Equipment ratings (a generator's 0.2 pu reactance) compare directly across
  machines of wildly different sizes.

A healthy grid keeps voltages within a tight band (about 0.95-1.05 pu). Slide a
base voltage and watch the per-unit voltage of a fixed 138 kV node move:

```plot
{"title": "Per-unit voltage of a 138 kV node vs chosen base (slide base)", "xLabel": "actual voltage (kV)", "yLabel": "voltage (per-unit)", "xRange": [120, 150], "yRange": [0.85, 1.1], "grid": true, "controls": [{"name": "Vbase", "range": [132, 145], "value": 138, "label": "base voltage (kV)"}], "functions": [{"expr": "x/Vbase", "label": "V (pu)"}]}
```

## Phasors and the single-line diagram

In steady AC, a sinusoid $V_m\cos(\omega t + \theta)$ is fully captured by a
**phasor** - a complex number $V\angle\theta$ holding magnitude and angle. Then
$\vec{V} = \vec{I}\,Z$ is just complex multiplication.

Because a balanced three-phase system is symmetric, engineers draw it as a
**single-line diagram**: one line stands for all three phases, with standard
symbols for generators, transformers, buses, and loads.

```mermaid
flowchart LR
  GEN["generator"] --> T1["step-up xfmr"] --> BUS1["HV bus"]
  BUS1 --> LINE["transmission line"] --> BUS2["load bus"]
  BUS2 --> T2["step-down xfmr"] --> LOAD["load"]
```

## Real-world example

Every utility planning study - power flow, short-circuit, stability - runs in
per-unit on a single-line model. A generator rated "0.18 pu subtransient
reactance" tells a protection engineer the fault current instantly, no matter the
machine's MVA rating.

```matlab
Sbase = 100e6; Vbase = 138e3;      % 100 MVA, 138 kV
Zbase = Vbase^2/Sbase;             % base impedance (ohm)
Z_pu = (10 + 50j)/Zbase;           % a 10+j50 ohm line in per-unit
```

```python
Sbase = 100e6; Vbase = 138e3       # 100 MVA, 138 kV
Zbase = Vbase**2/Sbase             # base impedance (ohm)
Z_pu = (10 + 50j)/Zbase            # a 10+j50 ohm line in per-unit
```

**Next:** the journey from power plant to wall socket.
