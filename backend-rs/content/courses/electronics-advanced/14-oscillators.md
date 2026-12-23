# Oscillators

An **oscillator** turns DC power into a periodic AC waveform with **no input
signal** - the heartbeat of every radio, clock, and tone generator. The trick is
**positive feedback**: route the output back *in phase* so the circuit reinforces
its own signal.

## The Barkhausen criterion

For sustained oscillation the **loop gain** must satisfy, at the oscillation
frequency:

$$|A\beta| = 1 \quad\text{and}\quad \angle A\beta = 0^\circ \;(\text{or } 360^\circ).$$

In words: a signal that goes once around the loop comes back **the same size**
and **in phase**. To *start up*, you design $|A\beta|$ slightly **> 1** so circuit
noise grows; then a **nonlinearity** (a diode, a lamp, or the amplifier gently
clipping) trims the gain back to exactly 1, settling the amplitude - the **limit
cycle**. Press Play to watch it build:

```plot
{"title": "Oscillator startup: amplitude grows, then settles (limit cycle)", "xLabel": "time", "yLabel": "output", "xRange": [0, 12], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "w", "range": [2, 8], "value": 4, "label": "oscillation frequency"}], "animate": {"param": "t", "range": [0, 12], "label": "time"}, "functions": [{"expr": "(1 - exp(-0.4*x))*sin(w*x)", "label": "v(t)"}], "points": [{"xExpr": "t", "yExpr": "(1 - exp(-0.4*t))*sin(w*t)", "label": "now", "color": "#dc2626", "size": 6, "trail": true}]}
```

## The families

| Type | Frequency-setting element | $f$ | Use |
|------|---------------------------|-----|-----|
| **RC phase-shift** | 3 RC sections (60 deg each) | audio | simple sine |
| **Wien bridge** | RC bridge | $f = \dfrac{1}{2\pi R C}$ | low-distortion audio sine |
| **LC (Colpitts / Hartley)** | LC tank | $f = \dfrac{1}{2\pi\sqrt{LC}}$ | RF |
| **Crystal** | quartz resonator (huge Q) | very precise | clocks, MCUs, radios |
| **Relaxation (555)** | RC charge/discharge | $f \approx \dfrac{1.44}{(R_A + 2R_B)C}$ | square / timing |

```mermaid
flowchart LR
  AMP["amplifier (gain A)"] --> OUT["output"]
  OUT --> FB["frequency-selective feedback (beta)"]
  FB --> AMP
```

## Sine vs. square

**Harmonic** oscillators (RC, LC, crystal) make clean **sine** waves at the
frequency where the feedback phase hits 0 degrees. **Relaxation** oscillators
(the 555 timer, ring oscillators) charge and discharge a capacitor between two
thresholds, making **square/triangle** waves - cheap timing, not spectrally pure.

The **Wien bridge** has pedigree: it was the product in Hewlett-Packard's first
instrument (the HP 200A audio oscillator, 1939), whose amplitude was stabilised
by a light bulb's resistance rising as it warmed. **Crystal** oscillators, at the
other extreme, reach parts-per-million stability and clock nearly every digital
system you own.

```matlab
R=10e3; C=10e-9;  f_wien = 1/(2*pi*R*C);            % Wien bridge sine
L=1e-6; Ct=100e-12; f_lc = 1/(2*pi*sqrt(L*Ct));     % LC (RF)
Ra=10e3; Rb=47e3; C2=1e-6; f_555 = 1.44/((Ra+2*Rb)*C2);  % 555 square
```

```python
import numpy as np
R, C = 10e3, 10e-9
f_wien = 1/(2*np.pi*R*C)                             # Wien bridge
L, Ct = 1e-6, 100e-12
f_lc = 1/(2*np.pi*np.sqrt(L*Ct))                     # LC
Ra, Rb, C2 = 10e3, 47e3, 1e-6
f_555 = 1.44/((Ra + 2*Rb)*C2)                        # 555 astable
```

> **Practical insight:** pick by frequency and purity - **RC/Wien** for audio
> sines, **LC** for RF, **crystal** when accuracy matters, **555/relaxation** for
> cheap square-wave timing. And respect Barkhausen: too little loop gain and it
> never starts; too much and it clips and distorts.

**Next:** turning the wall socket into clean DC - power supplies.
