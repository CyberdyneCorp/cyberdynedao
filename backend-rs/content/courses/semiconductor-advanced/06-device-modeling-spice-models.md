# Device modeling & SPICE models

A circuit designer never re-derives device physics for every simulation. Instead
the physics is packaged into a **compact model** -- equations plus extracted
parameters -- that **SPICE** evaluates millions of times. This lesson bridges the
device physics you have learned to the models that engineers actually use.

## Model levels: a hierarchy of fidelity

| Level | Captures | Use |
|-------|----------|-----|
| **Square-law (Shichman-Hodges)** | the basic MOSFET I-V | hand analysis, teaching |
| **Level 2/3** | short-channel, mobility degradation | older nodes |
| **BSIM3/4/CMG** | DIBL, velocity sat, leakage, FinFET/GAA | modern foundry decks |
| **EKV / PSP** | continuous all-region, surface-potential | analog/RF precision |

**BSIM** (Berkeley Short-channel IGFET Model) is the industry standard -- a foundry
ships a **process design kit (PDK)** with hundreds of BSIM parameters per device,
fit to measured silicon.

```mermaid
flowchart LR
  PHYS["device physics"] --> MODEL["compact model (e.g. BSIM)"]
  MEAS["measured silicon"] --> EXTRACT["parameter extraction"]
  EXTRACT --> MODEL
  MODEL --> SPICE["SPICE: solve the circuit"]
```

## Parameter extraction

Extraction fits model parameters to measured I-V and C-V curves. For a MOSFET you
extract $V_{th}$, the transconductance parameter, mobility degradation, the DIBL
coefficient, and so on -- typically by sweeping bias and fitting regions of the
curve. A simple example: $V_{th}$ is the gate-voltage intercept of the linear-region
$I_D$ vs $V_{GS}$ extrapolation. Slide a fitted threshold against "measured" data:

```plot
{"title": "Vth extraction: fit a line, read the intercept (slide model Vth)", "xLabel": "Vgs (V)", "yLabel": "Id (mA)", "xRange": [0, 4], "yRange": [0, 12], "grid": true, "controls": [{"name": "Vth_fit", "range": [0.5, 2.5], "value": 1, "label": "model Vth (V)"}], "functions": [{"expr": "(x>Vth_fit)*4*(x-Vth_fit)", "label": "model: Id ~ (Vgs - Vth_fit)"}], "series": [{"points": [[1, 0], [1.5, 2], [2, 4], [2.5, 6], [3, 8], [3.5, 10]], "label": "measured data", "color": "#dc2626"}]}
```

## Temperature and corners

Models also carry **temperature coefficients** ($V_{th}$, mobility, and $I_S$ all
drift) and **process corners** -- the foundry characterises fast/slow N and P
transistors (FF, SS, FS, SF, TT) so designers can verify the circuit works across
the full manufacturing spread, not just the typical case.

## Real-world hook

Every chip you own was signed off in SPICE against a foundry PDK across corners,
voltages, and temperatures (**PVT**) before tape-out. Verilog-A lets engineers
write custom compact models for new devices (memristors, GaN HEMTs, photodiodes)
that standard simulators do not yet ship.

```matlab
% Square-law model evaluated like SPICE would, with a temperature shift
Vth0 = 1.0; tc = -2e-3; T = 85;       % Vth drifts -2 mV/degC
Vth = Vth0 + tc*(T - 27);
k = 2e-3; Vgs = 3;
Id = 0.5*k*max(0, Vgs - Vth)^2;
```

```python
Vth0, tc, T = 1.0, -2e-3, 85          # Vth drifts -2 mV/degC
Vth = Vth0 + tc*(T - 27)
k, Vgs = 2e-3, 3
Id = 0.5*k*max(0, Vgs - Vth)**2
```

**Next:** what wears a chip out -- reliability physics.
