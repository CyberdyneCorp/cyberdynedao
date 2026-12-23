# Microwave amplifiers & oscillators: gain, stability, noise figure & the LNA

Passive components only lose power; **active** devices (transistors) add gain and
generate signals. At microwave frequencies they are characterized - like
everything else - by S-parameters.

## Gain and matching

A transistor's available gain depends on how its input and output are matched. The
**transducer gain** combines the device's intrinsic $|S_{21}|^2$ with the source
and load match. Designers use the Smith chart to plot **constant-gain circles**
and choose a match that hits a gain target while staying stable.

## Stability: do not build an accidental oscillator

An amplifier is **unconditionally stable** if no passive source/load can make it
oscillate. The test uses the **Rollet stability factor**:

$$K = \frac{1 - |S_{11}|^2 - |S_{22}|^2 + |\Delta|^2}{2\,|S_{12}\,S_{21}|}
> 1, \quad |\Delta| < 1.$$

If $K < 1$ the device is only **conditionally** stable - certain source/load
impedances will make it oscillate. **Stability circles** on the Smith chart mark
the dangerous regions to avoid.

## Noise figure and the LNA

Every amplifier adds noise. The **noise figure** $F$ measures how much it degrades
the signal-to-noise ratio. In a chain, the **Friis noise formula** shows the
**first** stage dominates:

$$F_{total} = F_1 + \frac{F_2 - 1}{G_1} + \frac{F_3 - 1}{G_1 G_2} + \dots$$

So the **low-noise amplifier (LNA)** comes first and must have low $F$ and decent
gain - it sets the whole receiver's noise floor. Notice how a high first-stage
gain crushes the contribution of later stages:

```plot
{"title": "Cascade noise figure: a good LNA hides later stages (slide LNA gain)", "xLabel": "LNA gain G1 (dB)", "yLabel": "total noise figure (dB)", "xRange": [5, 30], "yRange": [1, 8], "grid": true, "controls": [{"name": "F2dB", "range": [3, 12], "value": 8, "label": "2nd-stage NF (dB)"}], "functions": [{"expr": "10*log10(1.585 + (10^(F2dB/10) - 1)/10^(x/10))", "label": "F_total (F1=2dB)"}]}
```

## Oscillators: gain plus feedback

Take an amplifier, feed its output back **in phase** through a frequency-selective
network with loop gain >= 1, and it oscillates (the Barkhausen idea). At microwave
frequencies the resonator is a **dielectric resonator**, a cavity, or a varactor-
tuned tank (a **VCO**). Oscillators provide the **local oscillator** for mixers
and the carrier for transmitters; their **phase noise** is the key spec.

```mermaid
flowchart LR
  ANT["antenna"] --> LNA["LNA (low NF, sets noise floor)"]
  LNA --> MIX["mixer"]
  LO["oscillator / VCO"] --> MIX
  MIX --> IF["IF stages"]
```

## Real applications

- **Satellite LNB**: the LNA sits right at the dish feed to set a low noise floor
  before any cable loss.
- **Cellular power amplifiers** push tens of watts efficiently (and must stay
  stable into a varying antenna match).
- **VCOs/PLLs** synthesize the precise frequencies every radio tunes to.

```matlab
F1 = 10^(2/10); G1 = 10^(15/10);   % LNA: 2 dB NF, 15 dB gain
F2 = 10^(8/10);                    % next stage 8 dB NF
F_tot = F1 + (F2 - 1)/G1;
NF_dB = 10*log10(F_tot)            % ~2.2 dB total
```

```python
import numpy as np
F1, G1 = 10**(2/10), 10**(15/10)   # 2 dB NF, 15 dB gain LNA
F2 = 10**(8/10)
F_tot = F1 + (F2 - 1)/G1
NF_dB = 10*np.log10(F_tot)         # ~2.2 dB
```

> **Practical insight:** put your **best (lowest-NF) amplifier first** and give it
> enough gain to swamp later stages. After ~15-20 dB of low-noise gain, the rest
> of the chain barely matters for noise.

**Next:** assembling the whole radio - the RF front-end.
