# Reliability physics: hot carriers, electromigration, TDDB & ESD

A chip that works on day one must keep working for ten years. **Reliability
physics** studies the slow (and fast) wear-out mechanisms, so designers can keep
fields, currents, and temperatures inside safe limits.

## The wear-out mechanisms

- **Hot-carrier injection (HCI)** -- in the high field near the drain, carriers gain
  enough energy to be injected into the gate oxide, trapping charge and **shifting
  $V_{th}$** over time. Worse for short channels and high voltage.
- **Bias-temperature instability (NBTI/PBTI)** -- gate-bias + temperature slowly
  creates oxide/interface traps, again drifting $V_{th}$. A leading aging mechanism
  in modern nodes.
- **Time-dependent dielectric breakdown (TDDB)** -- the gate oxide accumulates
  defects under field until a conductive path punches through and the gate fails.
- **Electromigration (EM)** -- high current density in a metal wire literally pushes
  metal atoms along, opening voids (and growing hillocks) until the wire fails. Set
  by **Black's equation**.

## Acceleration: why heat and field are the enemy

Most mechanisms accelerate with temperature via an **Arrhenius** law, and EM also
with current density (Black's equation):

$$\text{MTTF} = \frac{A}{J^{n}}\,\exp\!\left(\frac{E_a}{k_B T}\right).$$

Lifetime falls **exponentially** as temperature rises -- a few tens of degrees can
halve it. Slide the activation energy and watch how steeply lifetime drops with
temperature:

```plot
{"title": "Arrhenius lifetime vs temperature (slide activation energy Ea)", "xLabel": "temperature (deg C)", "yLabel": "relative log10 lifetime", "xRange": [25, 150], "yRange": [-4, 1], "grid": true, "controls": [{"name": "Ea", "range": [0.3, 1.2], "value": 0.7, "label": "activation energy Ea (eV)"}], "functions": [{"expr": "Ea*5040*(1/(x+273) - 1/398)", "label": "log10 MTTF (Arrhenius)"}]}
```

(The $5040$ folds in $1/(k_B \ln 10)$ in eV/K so the curve is readable; reference
temperature 125 C = 398 K.)

Electromigration risk rises sharply with current density, so wide power rails and
current-density design rules exist for exactly this:

```plot
{"title": "Electromigration MTTF vs current density (Black's law, slide exponent)", "xLabel": "current density J (relative)", "yLabel": "relative MTTF", "xRange": [1, 5], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "nexp", "range": [1, 2], "value": 2, "label": "Black exponent n"}], "functions": [{"expr": "1/pow(x, nexp)", "label": "MTTF ~ 1/J^n"}]}
```

## ESD -- the fast killer

**Electrostatic discharge** is the *sudden* failure: a few kilovolts from a human
touch dump amps into a pin in nanoseconds, blowing oxides and melting junctions.
Chips include on-die **ESD protection** (clamps and diodes that shunt the surge to
the rails) and fabs enforce grounded wrist-straps and ionisers.

```mermaid
stateDiagram-v2
  [*] --> Healthy
  Healthy --> Aged: HCI / NBTI / EM (years)
  Healthy --> Dead: ESD / TDDB punch-through (instant)
  Aged --> Dead: parameter drift past spec
```

## Real-world hook

Reliability physics sets a chip's **operating voltage, max current density, and
junction-temperature limits**, and the **burn-in** and qualification tests
(JEDEC). Automotive (AEC-Q100), aerospace, and medical parts are derated and
screened far harder than consumer parts for exactly these mechanisms.

```matlab
Ea = 0.7; kB = 8.617e-5;              % activation energy (eV), Boltzmann
T1 = 273+55; T2 = 273+125;
accel = exp(Ea/kB*(1/T1 - 1/T2));     % how much faster aging is at 125C vs 55C
```

```python
import numpy as np
Ea, kB = 0.7, 8.617e-5                # eV, Boltzmann (eV/K)
T1, T2 = 273+55, 273+125
accel = np.exp(Ea/kB*(1/T1 - 1/T2))   # aging acceleration 125C vs 55C
```

**Next:** simulate scaling and subthreshold leakage yourself.
