# DSP for communications

Every modern radio - WiFi, 5G, GPS, a TV remote, a satellite link - is mostly
**DSP**. The analog front end just shifts frequency; the real work of shaping,
recovering, and cleaning up symbols happens in the digital domain.

## The matched filter: best detection in noise

To decide which symbol was sent through a noisy channel, correlate the received
signal with a **template** of the expected pulse. The **matched filter**
(impulse response = the time-reversed transmit pulse) **maximises the
signal-to-noise ratio** at the sampling instant - it is provably the optimal
linear detector in white noise. It is why your receiver still works at the edge
of range, and it is mathematically the same correlation that **radar** and **GPS**
use to find a faint echo or lock a code.

$$\mathrm{SNR}_{out} \text{ is maximised when } h[n] = s[-n].$$

## Equalization: undo the channel

A real channel **smears** each symbol into the next - **inter-symbol interference
(ISI)** - because of multipath and limited bandwidth. An **equalizer** is an
(often adaptive, LMS/RLS) filter that **inverts the channel** to reopen the eye.
The **eye diagram** is the field's favourite tool: overlay many symbol periods and
a wide-open "eye" means clean detection; a closed eye means errors. Slide the ISI
to watch the eye close:

```plot
{"title": "Eye diagram opening: more ISI closes the eye (slide ISI)", "xLabel": "time within symbol", "yLabel": "amplitude", "xRange": [-1, 1], "yRange": [-1.3, 1.3], "grid": true, "controls": [{"name": "isi", "range": [0, 0.9], "value": 0.2, "label": "inter-symbol interference"}], "functions": [{"expr": "(1-isi)*cos(pi*x/2)", "label": "upper trace", "color": "#16a34a"}, {"expr": "-(1-isi)*cos(pi*x/2)", "label": "lower trace", "color": "#dc2626"}]}
```

## Synchronization: line up in time and frequency

The receiver does not know exactly when a symbol starts (**timing recovery**) or
the transmitter's exact carrier frequency/phase (**carrier recovery**). DSP loops
- the **PLL (phase-locked loop)**, early-late gate, Costas loop - track and lock
these. Get synchronization wrong and even a perfect equalizer reads garbage.

```mermaid
flowchart LR
  RX["received samples"] --> MF["matched filter"]
  MF --> SYNC["timing & carrier sync (PLL)"]
  SYNC --> EQ["adaptive equalizer (LMS)"]
  EQ --> DEC["symbol decision"]
  DEC --> BITS["bits out"]
```

```matlab
pulse = ones(1,8)/sqrt(8);          % transmit pulse
mf = fliplr(pulse);                 % matched filter = time-reversed pulse
r  = conv(rx, mf);                  % correlate
sym = r(8:8:end);                   % sample at symbol centres
```

```python
import numpy as np
pulse = np.ones(8)/np.sqrt(8)       # transmit pulse
mf = pulse[::-1]                    # matched filter = time-reversed pulse
r = np.convolve(rx, mf)             # correlate
sym = r[7::8]                       # sample at symbol centres
```

> **Practical insight:** the receiver chain is an order of operations - matched
> filter, **then** synchronize, **then** equalize, **then** decide. Modern systems
> (OFDM in WiFi/5G) lean hard on the FFT to turn a messy multipath channel into
> many simple flat subchannels, each easy to equalize with one complex multiply.

**Next:** making it run in real time - embedded DSP.
