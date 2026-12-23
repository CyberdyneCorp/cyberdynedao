# The AWGN channel & detection

The simplest, most fundamental channel adds **Additive White Gaussian Noise**
(AWGN): the received sample is the sent symbol plus a Gaussian random number.
Every received constellation point is a fuzzy cloud:

$$r = s + n, \qquad n \sim \mathcal{N}(0, N_0/2).$$

## The matched filter: best SNR before deciding

Given a known pulse shape in noise, the **matched filter** -- correlating the
received signal with a time-reversed copy of the pulse -- maximizes the
signal-to-noise ratio at the sampling instant. It is provably the optimal front
end for an AWGN channel, which is why every receiver has one.

```mermaid
flowchart LR
  RX["received r(t)"] --> MF["matched filter"]
  MF --> SMP["sample at symbol time"]
  SMP --> DEC["decision rule (nearest symbol)"]
  DEC --> BITS["bits out"]
```

## The decision rule

After the matched filter, decide which symbol was most likely sent. For equal
priors and Gaussian noise this is the **minimum-distance rule**: pick the
constellation point closest to the received sample. The boundaries between
regions are the **decision boundaries** (for BPSK, simply $r > 0$ means "1").

## BER intuition: it is all about distance over noise

The bit error rate falls **exponentially** as you separate the symbols relative
to the noise. For BPSK and QPSK,

$$P_b = Q\!\left(\sqrt{\tfrac{2E_b}{N_0}}\right).$$

Small increases in $E_b/N_0$ buy huge drops in error rate -- the curve plunges
off a cliff (here approximated with $0.5\,e^{-E_b/N_0}$ for the in-browser plot):

```plot
{"title": "BPSK BER falls off a cliff with Eb/N0 (approx)", "xLabel": "Eb/N0 (linear)", "yLabel": "bit error rate (approx)", "xRange": [0, 12], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "0.5*exp(-x)", "label": "approx Pb ~ 0.5 exp(-Eb/N0)"}]}
```

```matlab
EbN0_dB = 8;
EbN0 = 10^(EbN0_dB/10);
Pb = qfunc(sqrt(2*EbN0));        % BPSK BER (uses Communications Toolbox)
```

```python
import numpy as np
from math import erfc
EbN0_dB = 8
EbN0 = 10**(EbN0_dB/10)
Pb = 0.5*erfc(np.sqrt(EbN0))     # BPSK BER, Q(x) = 0.5 erfc(x/sqrt(2))
```

> **Practical insight:** "link budget" engineering is exactly this -- add up gains
> and losses to find the $E_b/N_0$ at the receiver, then read the BER off the
> curve. A 3 dB margin is cheap insurance against fading.

**Next:** build it and see the constellation, eye, and BER yourself.
