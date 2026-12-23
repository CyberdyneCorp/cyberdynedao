# Digital modulation basics

To send bits over the air or a cable you ride them on a sinusoidal **carrier**
by varying one of its three properties:

| Scheme | What varies | Bit example |
|--------|-------------|-------------|
| **ASK** (amplitude) | amplitude | on/off keying (optical fiber, IR remotes) |
| **FSK** (frequency) | frequency | Bluetooth GFSK, old modems, LoRa |
| **PSK** (phase) | phase | BPSK on GPS, QPSK on satellite/Wi-Fi |

$$s(t) = A(t)\cos\!\big(2\pi f_c t + \phi(t)\big).$$

Watch all three keying the *same* bit pattern 1 0 1 1 0 onto a carrier:

```plot
{"title": "Three modulations of the same bits 1 0 1 1 0", "xLabel": "time (symbol units)", "yLabel": "amplitude", "xRange": [0, 5], "yRange": [-2, 8], "grid": true, "functions": [{"expr": "6 + ((floor(x)==0)+(floor(x)==2)+(floor(x)==3))*cos(2*pi*3*x)", "label": "ASK (on/off)", "color": "#2563eb"}, {"expr": "3 + cos(2*pi*if((floor(x)==0)+(floor(x)==2)+(floor(x)==3) > 0, 4, 2)*x)", "label": "FSK (freq)", "color": "#16a34a"}, {"expr": "cos(2*pi*3*x + pi*(((floor(x)==1)+(floor(x)==4)) > 0))", "label": "PSK (phase)", "color": "#dc2626"}]}
```

## The constellation: the I/Q plane

The cleanest way to picture digital modulation is the **constellation**: plot
each symbol as a point on the in-phase ($I$) / quadrature ($Q$) plane. Any symbol
is $I\cos(2\pi f_c t) - Q\sin(2\pi f_c t)$, so a point $(I, Q)$ *is* a waveform.

**BPSK** uses two antipodal points (1 bit/symbol); **QPSK** uses four points at
the corners (2 bits/symbol) for the same bandwidth:

```plot
{"title": "BPSK (2 points) vs QPSK (4 points) constellations", "xLabel": "in-phase I", "yLabel": "quadrature Q", "xRange": [-1.5, 1.5], "yRange": [-1.5, 1.5], "grid": true, "points": [{"x": 1, "y": 0, "label": "BPSK 1", "color": "#2563eb", "size": 9}, {"x": -1, "y": 0, "label": "BPSK 0", "color": "#2563eb", "size": 9}, {"x": 0.707, "y": 0.707, "label": "QPSK 00", "color": "#dc2626", "size": 7}, {"x": -0.707, "y": 0.707, "label": "QPSK 01", "color": "#dc2626", "size": 7}, {"x": -0.707, "y": -0.707, "label": "QPSK 11", "color": "#dc2626", "size": 7}, {"x": 0.707, "y": -0.707, "label": "QPSK 10", "color": "#dc2626", "size": 7}]}
```

QPSK doubles the data rate of BPSK in the same bandwidth at the **same** energy
per bit -- a free lunch that explains its popularity (GPS, satellite, cellular
control channels).

```matlab
bits = [0 0 0 1 1 1 1 0];
sym  = bits(1:2:end)*2-1 + 1j*(bits(2:2:end)*2-1);   % QPSK symbols
sym  = sym/sqrt(2);                                  % unit energy
```

```python
import numpy as np
bits = np.array([0,0,0,1,1,1,1,0])
I = bits[0::2]*2 - 1
Q = bits[1::2]*2 - 1
sym = (I + 1j*Q)/np.sqrt(2)                           # QPSK, unit energy
```

**Next:** the channel that fights you -- AWGN and how to detect through it.
