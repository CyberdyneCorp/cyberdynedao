# Power integrity & PDN analysis

**Power integrity (PI)** asks: does every chip see a clean, stable supply across
all frequencies, even as it draws fast transient current? The tool is the **PDN
impedance profile** versus frequency, compared to a **target impedance**.

## The target impedance

If a chip may step its current by $\Delta I$ and you allow a supply ripple
$\Delta V$, the PDN must satisfy, at **every** frequency of interest:

$$Z_{PDN}(f) \le Z_{target} = \frac{\Delta V}{\Delta I}.$$

A modern core might allow only 30 mV on a 20 A step - a target near **1.5
milliohm**, flat to tens of MHz. That is extraordinarily low and only achievable
with planes plus a designed capacitor network.

## The PDN is a chain of resonators

Each piece covers a frequency band:

| Element | Helps in band |
|---------|---------------|
| VRM (regulator) + bulk caps | DC to ~100 kHz |
| Electrolytic / large MLCC | ~100 kHz to ~1 MHz |
| Mid MLCC (1-10 uF) | ~1 to ~20 MHz |
| Small MLCC (10-100 nF) | ~20 to ~200 MHz |
| On-package / on-die caps | > 200 MHz |

Where two stages overlap, their inductance and capacitance can form an
**anti-resonance** - a *peak* in impedance that may poke above target. PI design
is largely about flattening these peaks. Slide the number of decoupling caps and
watch the impedance profile drop toward target:

```plot
{"title": "PDN impedance vs frequency (slide number of decoupling caps)", "xLabel": "frequency (MHz)", "yLabel": "|Z_PDN| (milliohm)", "xRange": [1, 200], "yRange": [0, 20], "grid": true, "controls": [{"name": "N", "range": [1, 30], "value": 8, "label": "number of caps N"}], "functions": [{"expr": "1.5 + 60/N + 0.06*x", "label": "|Z_PDN|"}, {"expr": "5", "label": "target", "color": "#dc2626"}]}
```

## Designing the decoupling network

1. Compute $Z_{target}$ from the chip's $\Delta V$, $\Delta I$.
2. Pick capacitor **values** so their self-resonances tile the frequency range.
3. Choose **quantities** so the parallel impedance stays under target between
   resonances (more caps in parallel = lower $Z$, and they split current).
4. **Minimise mounting inductance** (short, fat vias; caps near the chip).
5. Verify with a PDN simulator (or measure with a VNA on a prototype).

```mermaid
flowchart LR
  VRM["VRM + bulk"] --> BULK["bulk caps (low f)"]
  BULK --> MID["mid MLCC"]
  MID --> SMALL["small MLCC (high f)"]
  SMALL --> DIE["on-die caps"]
  DIE --> CORE["chip core"]
```

```matlab
dV = 0.030; dI = 20;               % 30 mV on a 20 A step
Ztarget = dV/dI;                   % 0.0015 ohm = 1.5 milliohm
N = 10; Zcap = 0.02;               % each cap ~20 milliohm at its resonance
Zpar = Zcap/N;                     % N in parallel -> 2 milliohm
```

```python
dV, dI = 0.030, 20                 # 30 mV on a 20 A step
Ztarget = dV/dI                    # 1.5 milliohm
N, Zcap = 10, 0.02
Zpar = Zcap/N                      # 2 milliohm
```

> **Practical insight:** do not just sprinkle "100 nF per pin." Compute the target,
> tile the resonances, watch for **anti-resonant peaks** between stages, and put
> the highest-frequency caps closest to the die.

**Next:** the hardest neighbours - RF and mixed-signal layout.
