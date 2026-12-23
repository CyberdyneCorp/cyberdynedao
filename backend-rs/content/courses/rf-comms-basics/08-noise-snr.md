# Noise & SNR

Every receiver fights **noise** - random fluctuations that bury weak signals and
flip bits. Understanding it sets the floor for everything else.

## Thermal (Johnson-Nyquist) noise

Any resistor at temperature $T$ generates noise power proportional to bandwidth:

$$P_n = k_B\,T\,B,$$

where $k_B = 1.38 \times 10^{-23}$ J/K. At room temperature this is about
$-174$ dBm per hertz of bandwidth - the fundamental floor. **Wider bandwidth =
more noise**, one more reason bandwidth is precious. Slide temperature:

```plot
{"title": "Thermal noise power vs bandwidth (slide temperature)", "xLabel": "bandwidth B (MHz)", "yLabel": "noise power (relative)", "xRange": [0, 100], "yRange": [0, 4.5], "grid": true, "controls": [{"name": "T", "range": [100, 400], "value": 290, "label": "temperature T (K)"}], "functions": [{"expr": "(T/290)*(x/100)*4", "label": "Pn = k T B (scaled)"}]}
```

## Noise figure: how much a stage degrades SNR

Every amplifier and mixer adds its own noise. The **noise figure** $F$ (in dB)
measures how much a stage worsens the SNR:

$$F_{dB} = \mathrm{SNR_{in,dB}} - \mathrm{SNR_{out,dB}}.$$

Cascaded stages combine by **Friis' noise formula** - the *first* stage
dominates, which is why a receiver's front-end **low-noise amplifier** (LNA)
matters most.

## From SNR to bit errors

For digital links the figure of merit is $E_b/N_0$ (energy per bit over noise
density). Higher $E_b/N_0$ means a lower **bit-error rate** (BER). The
relationship is a steep "waterfall" - a few dB of SNR can take BER from awful to
essentially error-free:

```plot
{"title": "BER waterfall: bit-error rate falls steeply with SNR", "xLabel": "Eb/N0 (dB)", "yLabel": "log10(BER)", "xRange": [0, 12], "yRange": [-7, 0], "grid": true, "functions": [{"expr": "log10(0.5*exp(-pow(10,x/10)/2))", "label": "approx log10(BER)"}]}
```

```matlab
kB = 1.38e-23; T = 290; B = 1e6;
Pn_dBm = 10*log10(kB*T*B/1e-3);    % ~ -114 dBm in 1 MHz
F_dB = SNR_in_dB - SNR_out_dB;     % noise figure
```

```python
import numpy as np
kB, T, B = 1.38e-23, 290, 1e6
Pn_dBm = 10*np.log10(kB*T*B/1e-3)  # ~ -114 dBm in 1 MHz
# F_dB = SNR_in_dB - SNR_out_dB    # noise figure of a stage
```

> **Practical insight:** to improve a link you can raise transmit power, narrow
> bandwidth, lower the receiver noise figure (better LNA, cooler front-end), or
> add coding gain (Intermediate course). Each buys SNR differently.

**Next:** build a modulator yourself and see its spectrum.
