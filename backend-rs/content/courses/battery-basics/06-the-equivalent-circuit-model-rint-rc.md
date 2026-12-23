# The equivalent-circuit model: Rint & RC

To **simulate** a cell (and to build a BMS that estimates its state), engineers
replace the messy electrochemistry with an **equivalent circuit** of an ideal
voltage source plus resistors and capacitors that reproduce the measured
behaviour.

## The Rint model (the simplest)

A voltage source equal to $\text{OCV}(SoC)$ in series with a single internal
resistance $R_0$:

$$V_{term} = \text{OCV}(SoC) - I\,R_0.$$

```mermaid
flowchart LR
  OCV["OCV(SoC) source"] --> R0["R0 (series resistance)"]
  R0 --> TPLUS["terminal +"]
  GND["terminal -"] --> OCV
```

It captures the instant voltage drop under load - good enough for first-order
energy bookkeeping, but it ignores the cell's **dynamics**: real cells don't jump
to a new voltage instantly, they **relax** over seconds to minutes.

## The Thevenin / RC model (the workhorse)

Add a **parallel RC branch** ($R_1$ with $C_1$) in series. The RC pair models
**polarization** - the slow voltage recovery you see when you stop drawing
current. After a current step the RC voltage builds up (or decays) with time
constant $\tau = R_1 C_1$:

$$V_{term} = \text{OCV}(SoC) - I\,R_0 - V_1, \qquad \tau = R_1 C_1.$$

```mermaid
flowchart LR
  OCV["OCV(SoC)"] --> R0["R0"]
  R0 --> RC["R1 || C1 (polarization)"]
  RC --> TPLUS["terminal +"]
```

Press Play to watch the terminal voltage recover after the load is removed (the
RC branch relaxing back toward OCV):

```plot
{"title": "Voltage relaxation after a load step (RC model, slide tau)", "xLabel": "time (s)", "yLabel": "terminal voltage (V)", "xRange": [0, 60], "yRange": [3.4, 3.85], "grid": true, "controls": [{"name": "tau", "range": [5, 40], "value": 15, "label": "RC time constant tau (s)"}], "animate": {"param": "t", "range": [0, 60], "label": "time (s)"}, "functions": [{"expr": "3.8 - 0.3*exp(-x/tau)", "label": "Vterm relaxing to OCV"}], "points": [{"xExpr": "t", "yExpr": "3.8 - 0.3*exp(-t/tau)", "label": "now", "color": "#dc2626", "size": 6, "trail": true}]}
```

Two RC branches (a **second-order Thevenin model**) capture both a fast and a
slow relaxation even better - the standard in production BMS firmware.

```matlab
OCV = 3.8; R0 = 0.03; R1 = 0.02; C1 = 800;  % ohm, ohm, farad
tau = R1 * C1;                               % 16 s polarization
I = 2;                                       % A discharge
% first-order ODE: dV1/dt = -V1/tau + I/C1, Vterm = OCV - I*R0 - V1
```

```python
OCV, R0, R1, C1 = 3.8, 0.03, 0.02, 800       # ohm, ohm, farad
tau = R1 * C1                                 # 16 s polarization
I = 2                                         # A discharge
# dV1/dt = -V1/tau + I/C1, Vterm = OCV - I*R0 - V1
```

> **Practical insight:** the Rint model is one parameter and runs anywhere; the
> RC model adds the dynamics a BMS needs to track voltage during real drive
> cycles. The Advanced course fits these parameters to data and feeds them to a
> Kalman filter.

**Next:** what goes wrong - safety and degradation.
