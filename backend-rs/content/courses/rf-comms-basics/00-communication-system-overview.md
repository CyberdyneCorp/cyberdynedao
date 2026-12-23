# Communication system overview

Every communication system - a phone call, Wi-Fi, a deep-space probe - is the
same three-box chain: **transmitter**, **channel**, **receiver**.

```mermaid
flowchart LR
  SRC["source (voice, data)"] --> TX["transmitter: modulate + amplify"]
  TX --> CH["channel: cable / fiber / air"]
  CH --> RX["receiver: amplify + demodulate"]
  RX --> SINK["sink (speaker, screen)"]
  NOISE["noise + interference"] --> CH
```

The transmitter turns information into a signal the channel can carry; the
channel adds **attenuation, distortion, and noise**; the receiver recovers the
original information as best it can.

## Bandwidth: the most precious resource

**Bandwidth** $B$ is the span of frequencies a signal occupies (in Hz). It is
finite and shared - regulators auction it, and every system fights to send more
bits in less of it. A voice call needs ~$3.4$ kHz; FM radio ~$200$ kHz; a 5G
channel up to $100$ MHz.

## The decibel: ratios on a log scale

Signals span enormous ranges (a received signal can be a **trillionth** of the
transmitted one), so we use the **decibel**:

$$G_{dB} = 10\,\log_{10}\!\left(\frac{P_{out}}{P_{in}}\right), \qquad
V_{dB} = 20\,\log_{10}\!\left(\frac{V_{out}}{V_{in}}\right).$$

A gain of $10\times$ in power is $+10$ dB; $\times 2$ is ~$+3$ dB; halving is
$-3$ dB. Decibels turn multiply/divide into add/subtract - so a whole signal
chain is just a sum. Slide the power ratio:

```plot
{"title": "The decibel: dB vs power ratio (slide the reference)", "xLabel": "power ratio Pout/Pin", "yLabel": "gain (dB)", "xRange": [0.1, 100], "yRange": [-12, 22], "grid": true, "controls": [{"name": "ref", "range": [0.5, 4], "value": 1, "label": "reference scale"}], "functions": [{"expr": "10*log10(x/ref)", "label": "G_dB = 10 log10(P/ref)"}]}
```

## Signal-to-noise ratio (SNR)

Quality is set not by raw signal strength but by signal **relative to noise**:

$$\mathrm{SNR} = \frac{P_{signal}}{P_{noise}}, \qquad
\mathrm{SNR_{dB}} = 10\,\log_{10}(\mathrm{SNR}).$$

A high SNR sounds clear; a low SNR is static and dropped bits. Almost every
later idea - modulation choice, coding, capacity - is about spending bandwidth
and power to win SNR.

```matlab
Psig = 1e-3; Pnoise = 1e-6;
snr_dB  = 10*log10(Psig/Pnoise);   % 30 dB
gain_dB = 10*log10(1000);          % +30 dB power gain
```

```python
import numpy as np
Psig, Pnoise = 1e-3, 1e-6
snr_dB = 10*np.log10(Psig/Pnoise)  # 30 dB
gain_dB = 10*np.log10(1000)        # +30 dB
```

**Next:** the oldest way to put information on a carrier - amplitude modulation.
