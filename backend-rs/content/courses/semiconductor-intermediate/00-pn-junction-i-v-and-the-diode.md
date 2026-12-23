# PN junction I-V and the diode

Apply a voltage to the equilibrium junction and the standoff breaks. The result
is the **diode**: an exponential, one-way current.

## Forward and reverse bias

- **Forward bias** (p-side positive): the applied voltage **opposes** the built-in
  field, shrinking the depletion region. Majority carriers flood across, get
  injected as minority carriers, and recombine -- current rises **exponentially**.
- **Reverse bias** (p-side negative): the applied voltage **adds** to the built-in
  field, widening depletion. Only a tiny **saturation current** $I_S$ leaks.

The whole curve is the **Shockley diode equation**:

$$I = I_S\left(e^{V/(n V_T)} - 1\right), \qquad V_T = \frac{kT}{q} \approx 26\ \text{mV}.$$

The ideality factor $n$ is 1 (ideal diffusion) to 2 (recombination-dominated).
The exponential gives the famous **knee** near 0.6-0.7 V for silicon:

```plot
{"title": "Diode I-V: the exponential forward knee (slide ideality n)", "xLabel": "diode voltage V (V)", "yLabel": "current (mA)", "xRange": [-0.2, 0.8], "yRange": [-2, 60], "grid": true, "controls": [{"name": "n", "range": [1, 2], "value": 1, "label": "ideality factor n"}], "functions": [{"expr": "0.00000001*(exp(x/(n*0.02585)) - 1)", "label": "I = Is(exp(V/nVt)-1), mA"}]}
```

## Saturation current and temperature

$I_S$ scales with $n_i^2$, so it **doubles roughly every 5-8 K**. That is why a
diode's forward drop **falls about 2 mV per degree C** at fixed current -- the
basis of a cheap temperature sensor, and a headache for current mirrors.

## Breakdown

Push reverse bias far enough and current suddenly soars at the **breakdown
voltage** $V_{BR}$, by two mechanisms:

- **Avalanche** -- carriers gain enough energy to knock out more carriers (impact
  ionisation); dominant above ~6 V.
- **Zener (tunneling)** -- in heavily-doped, thin junctions, electrons tunnel
  straight through; dominant below ~5 V.

```mermaid
stateDiagram-v2
  [*] --> Reverse
  Reverse --> Forward: V > 0 (knee ~0.7V)
  Reverse --> Breakdown: V < -Vbr
  Forward --> Reverse: V < 0
```

## Real-world hook

- **Rectifiers** turn AC to DC (power supplies).
- **Zener / TVS diodes** clamp and protect (deliberate breakdown).
- **Schottky diodes** (metal-semiconductor) have a low ~0.3 V drop and no stored
  charge -- fast switching supplies.
- **Varactors** use the bias-dependent junction capacitance to tune RF circuits.

```matlab
Is = 1e-12; Vt = 0.02585; n = 1;
V = linspace(-0.2, 0.8, 200);
I = Is*(exp(V/(n*Vt)) - 1);     % Shockley equation (A)
```

```python
import numpy as np
Is, Vt, n = 1e-12, 0.02585, 1
V = np.linspace(-0.2, 0.8, 200)
I = Is*(np.exp(V/(n*Vt)) - 1)   # Shockley equation
```

**Next:** stack two junctions -- the BJT.
