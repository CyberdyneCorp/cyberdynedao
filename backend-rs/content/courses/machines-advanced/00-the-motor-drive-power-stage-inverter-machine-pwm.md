# The motor-drive power stage: inverter, machine & PWM

A modern **drive** sits between a fixed DC bus (from the grid via a rectifier, or
a battery) and the motor, and synthesizes whatever voltages and frequency the
motor needs. The heart is the **three-phase voltage-source inverter**: six
transistors (IGBTs or SiC/GaN MOSFETs) in three half-bridge **legs**.

```mermaid
flowchart LR
  DC["DC bus (battery / rectifier)"] --> INV["3-phase inverter (6 switches)"]
  CTRL["controller (PWM)"] --> INV
  INV --> M["AC machine"]
  M --> ENC["position / current feedback"] --> CTRL
```

## Synthesizing AC from DC: PWM

Each leg can connect its phase to the **+** or **-** rail. By switching fast
(typically 4-20 kHz) and varying the **duty cycle**, the average phase voltage
follows any reference. Compare a sine reference to a triangle carrier and you get
**sinusoidal PWM** - the switch is on while reference > carrier:

```plot
{"title": "Sinusoidal PWM: reference vs triangle carrier (slide modulation depth)", "xLabel": "time (ms)", "yLabel": "normalized", "xRange": [0, 20], "yRange": [-1.2, 1.2], "grid": true, "controls": [{"name": "m", "range": [0.2, 1], "value": 0.8, "label": "modulation index m"}], "functions": [{"expr": "m*sin(2*pi*x/20)", "label": "sine reference", "color": "#dc2626"}, {"expr": "2*abs(2*(x*0.6 - floor(x*0.6 + 0.5))) - 1", "label": "triangle carrier", "color": "#94a3b8"}]}
```

## Modulation recap and the DC-bus limit

The **modulation index** $m$ sets how much of the DC bus the inverter uses. With
plain sine PWM the peak line voltage maxes at $m = 1$; **space-vector PWM (SVPWM)**
and third-harmonic injection squeeze out ~15% more, reaching a line voltage of

$$V_{line,max} = \frac{V_{dc}}{\sqrt{2}}.$$

Higher switching frequency means smoother current but more **switching losses** -
the central trade-off in drive design, and why SiC/GaN devices (faster, lower
loss) are taking over EVs.

```matlab
Vdc = 600; m = 0.9; fsw = 10e3;
Vphase_pk = m*Vdc/2;             % peak phase voltage (sine PWM)
Tsw = 1/fsw;                     % switching period (100 us)
```

```python
Vdc, m, fsw = 600, 0.9, 10e3
Vphase_pk = m*Vdc/2              # peak phase voltage (sine PWM)
Tsw = 1/fsw                      # switching period (100 us)
```

> **Real-world insight:** the same six-switch inverter runs in your EV traction
> drive, a factory VFD, a heat-pump compressor, and a solar string inverter -
> only the control software and switch ratings change.

**Next:** the simplest useful control law - scalar V/f.
