# PLLs and frequency synthesis

A **phase-locked loop** is a feedback system that forces a local oscillator to
track the **phase** of a reference. From that one idea comes clock generation,
frequency synthesis, clock-and-data recovery, and demodulation.

## The loop, block by block

```mermaid
flowchart LR
  REF["reference fref"] --> PFD["phase/freq detector"]
  PFD --> CP["charge pump"]
  CP --> LF["loop filter"]
  LF --> VCO["VCO -> fout"]
  VCO --> DIV["divide by N"]
  DIV --> PFD
```

- **Phase/frequency detector (PFD)** compares the reference phase to the divided
  feedback phase and emits up/down pulses.
- **Charge pump** turns those pulses into a current that dumps charge onto the
  loop filter.
- **Loop filter** (an RC network) integrates that charge into the **control
  voltage**, setting the loop bandwidth and stability.
- **VCO** (voltage-controlled oscillator) outputs a frequency proportional to its
  control voltage, $f_{out} = f_0 + K_{VCO} V_{ctrl}$.
- **Divider (/N)** in the feedback makes the loop synthesize $f_{out} = N
  f_{ref}$ - the basis of **frequency synthesis**.

## VCO tuning and the lock condition

The VCO's frequency rises linearly with control voltage (slide the gain $K_{VCO}$):

```plot
{"title": "VCO tuning: fout = f0 + Kvco * Vctrl, f0=1000 MHz (slide Kvco)", "xLabel": "control voltage (V)", "yLabel": "output frequency (MHz)", "xRange": [0, 1.8], "yRange": [900, 1300], "grid": true, "controls": [{"name": "Kvco", "range": [50, 200], "value": 100, "label": "VCO gain (MHz/V)"}], "functions": [{"expr": "1000 + Kvco*x", "label": "fout"}]}
```

In **lock**, the divided output phase tracks the reference: the PFD nets zero
average current and the control voltage holds steady at whatever value tunes the
VCO to $N f_{ref}$.

## Loop dynamics and jitter

A PLL is a second-order feedback system: too-low loop bandwidth tracks slowly and
lets the VCO's own noise through; too-high bandwidth lets reference noise through
and can ring. The remaining timing error is **jitter** (time domain) or **phase
noise** (frequency domain) - the spec that decides whether a clock is good enough
for an ADC's sampling instant or a radio's carrier. The settling of the control
voltage when the loop acquires lock - press Play:

```plot
{"title": "PLL control voltage settling into lock (press Play)", "xLabel": "time (normalized)", "yLabel": "control voltage (V)", "xRange": [0, 12], "yRange": [0, 1.4], "grid": true, "controls": [{"name": "zeta", "range": [3, 12], "value": 6, "label": "damping (higher = calmer)"}], "animate": {"param": "t", "range": [0, 12], "label": "time"}, "functions": [{"expr": "1 - exp(-zeta/10*x)*cos(1.2*x)", "label": "Vctrl(t)"}], "points": [{"xExpr": "t", "yExpr": "1 - exp(-zeta/10*t)*cos(1.2*t)", "label": "now", "color": "#dc2626", "size": 6, "trail": true}]}
```

```spice
* PLL pieces: charge pump into RC loop filter, VCO as a behavioral source
Icp ctrl 0 PULSE(0 50u 0 1n 1n 5n 100n)
R1 ctrl mid 10k
C1 mid 0 100p
C2 ctrl 0 10p
Bvco out 0 V='sin(6.283*(1e9 + 100e6*V(ctrl))*time)'
.tran 1n 5u
```

```python
import math

fref, N = 10e6, 100
fout = N * fref                     # synthesized output (1 GHz)
Kvco = 100e6                        # VCO gain (Hz/V)
Icp, R, C = 50e-6, 10e3, 100e-12
wn = math.sqrt(Icp * Kvco / (N * C))      # loop natural frequency (rad/s)
zeta = 0.5 * R * math.sqrt(Icp * Kvco * C / N)
print(fout, wn / (2 * math.pi), zeta)
```

**Real-world:** PLLs generate the multi-GHz clocks in every CPU and SoC,
synthesize the carrier in every Wi-Fi/cellular radio, recover the clock in
SerDes links (USB, PCIe, Ethernet), and demodulate FM. Jitter and phase noise are
the figures of merit that gate system performance.

**Next:** measure a converter's real resolution - simulate an ADC and a
delta-sigma spectrum.
