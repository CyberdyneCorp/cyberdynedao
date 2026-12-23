# MIMO and spatial multiplexing

**MIMO** (Multiple-Input Multiple-Output) puts several antennas at both ends and
exploits the *spatial* dimension. With $N_t$ transmit and $N_r$ receive antennas
the channel becomes a **matrix** $\mathbf{H}$, and you can do remarkable things.

## Two prizes: multiplexing and diversity

- **Spatial multiplexing** sends **independent** data streams from each antenna.
  In a rich-scattering channel the receiver separates them by solving a linear
  system, multiplying capacity by $\min(N_t, N_r)$ -- *more antennas, more bits*,
  no extra bandwidth or power.
- **Diversity** sends the **same** data over independent fading paths so it is
  unlikely *all* fade at once -- dramatically more reliable.

You cannot max both at once; you pick a point on the **diversity-multiplexing
tradeoff**. MIMO capacity grows linearly with the antenna count (slide $N_r$):

```plot
{"title": "MIMO capacity grows with min(Nt,Nr) (slide Nr)", "xLabel": "transmit antennas Nt", "yLabel": "capacity (x SISO)", "xRange": [1, 8], "yRange": [0, 9], "grid": true, "controls": [{"name": "Nr", "range": [1, 8], "value": 4, "label": "receive antennas Nr"}], "functions": [{"expr": "min(x, Nr)", "label": "approx capacity ~ min(Nt,Nr)"}]}
```

## Beamforming: aim the energy

With channel knowledge the transmitter can **weight** its antennas so the signals
**add in phase** at the intended receiver and cancel elsewhere -- a steerable
beam, with no moving parts. **Massive MIMO** (dozens to hundreds of antennas at a
5G base station) sharpens these beams and serves many users on the same
time/frequency by separating them in space:

```mermaid
flowchart LR
  TX1["antenna 1 (weight w1)"] --> AIR["combine in the air"]
  TX2["antenna 2 (weight w2)"] --> AIR
  TX3["antenna 3 (weight w3)"] --> AIR
  AIR --> UE["user (signals add in phase)"]
```

```matlab
H = (randn(4,4) + 1j*randn(4,4))/sqrt(2);   % 4x4 Rayleigh channel
SNR = 100;
C = log2(det(eye(4) + (SNR/4)*(H*H')));     % MIMO capacity (bits/s/Hz)
```

```python
import numpy as np
H = (np.random.randn(4,4) + 1j*np.random.randn(4,4))/np.sqrt(2)
SNR = 100
C = np.log2(np.real(np.linalg.det(np.eye(4) + (SNR/4)*(H @ H.conj().T))))
```

> **Practical insight:** MIMO + OFDM is the combination behind every modern high
> rate link -- the OFDM cyclic prefix turns the frequency-selective MIMO channel
> into many flat MIMO sub-channels you can solve one subcarrier at a time.

**Next:** simulate an OFDM symbol and the coding gain in code.
