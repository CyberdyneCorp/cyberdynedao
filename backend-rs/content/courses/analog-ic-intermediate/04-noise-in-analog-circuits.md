# Noise in analog circuits

Gain you can add; **noise** sets the floor you can never get below. Analog IC
design is largely a fight to keep the signal above the noise.

## The two fundamental noise sources

| Source | Origin | Spectrum | Model |
|--------|--------|----------|-------|
| **Thermal** (Johnson) | random carrier motion | flat (white) | resistor: $\overline{v_n^2} = 4kTR\,\Delta f$; MOS: $\overline{i_n^2} = 4kT\gamma g_m\,\Delta f$ |
| **Flicker** (1/f) | trapped charge at the gate oxide | rises at low $f$ | $\overline{v_n^2} = \frac{K}{C_{ox} W L}\frac{1}{f}\,\Delta f$ |

Thermal noise is white - the same at every frequency. Flicker noise dominates at
low frequencies and crosses the thermal floor at the **1/f corner**. Slide the
corner frequency:

```plot
{"title": "Input-referred noise: 1/f flicker + flat thermal (slide corner)", "xLabel": "frequency f (Hz, log feel)", "yLabel": "noise density (nV/rtHz)", "xRange": [1, 1000], "yRange": [0, 40], "grid": true, "controls": [{"name": "fc", "range": [10, 300], "value": 100, "label": "1/f corner frequency (Hz)"}], "functions": [{"expr": "10*sqrt(1 + fc/x)", "label": "total noise density"}]}
```

## Input-referred noise: the fair comparison

Every device in the chain adds noise, but a noise source after a gain stage
matters less (the signal is already big). To compare amplifiers fairly, refer all
the noise back to the **input**: divide each contribution by the gain ahead of it.
For an op-amp this makes the **input differential pair dominate** - which is why
those input transistors are large (low flicker) and biased for low thermal noise.

## SNR: the number that matters

The **signal-to-noise ratio** is the signal power over the integrated noise power:

$$\text{SNR (dB)} = 10\log_{10}\frac{P_{signal}}{P_{noise}}.$$

You buy SNR with power and area: bigger devices and more current lower the noise,
but cost battery and silicon. This SNR-power-area triangle is the central tension
of low-noise design, and it sets the resolution ceiling of the data converters in
the Advanced course.

```mermaid
flowchart LR
  TH["thermal: lower by more gm / current"] --> TOT["total input-referred noise"]
  FL["flicker: lower by bigger W*L, or chopping"] --> TOT
  TOT --> SNR["SNR -> resolution / ENOB"]
```

```spice
* Noise analysis: integrated input-referred noise of stage 1
M1 out in 0 0 nmos W=50u L=2u
Rd out vdd 20k
Vin in 0 0.9 AC 1
Vdd vdd 0 1.8
.model nmos NMOS (VTO=0.6 KP=120u LAMBDA=0.1 KF=1e-25)
.noise V(out) Vin dec 20 1 10Meg
```

```python
import math

k, T = 1.380649e-23, 300.0
R = 20e3
vn_thermal = math.sqrt(4 * k * T * R)        # V/sqrt(Hz)
gm, gamma = 1e-3, 0.67
in_mos = math.sqrt(4 * k * T * gamma * gm)   # A/sqrt(Hz)
vn_in = in_mos / gm                          # input-referred (V/sqrt(Hz))
print(vn_thermal * 1e9, "nV/rtHz", vn_in * 1e9, "nV/rtHz")
```

**Real-world:** noise sets the smallest signal a hearing aid, ECG, radio
receiver, or image sensor can resolve. **Chopping** and **correlated double
sampling** (used in CMOS image sensors and precision amps) specifically cancel the
flicker noise the diff pair would otherwise contribute.

**Next:** building a stable reference voltage that ignores temperature - the
bandgap.
