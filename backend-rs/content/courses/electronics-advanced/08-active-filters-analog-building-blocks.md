# Active filters & analog building blocks

Passive RC filters are gentle and sag under load. Add an op-amp and you get
**active filters**: gain, sharp roll-off, and a buffered output that doesn't
care about the next stage.

## Why active wins

- **Gain in the passband** (passive filters only attenuate).
- **No loading** - the op-amp output drives the next stage stiffly.
- **High-order responses** built from cascaded stages: **Butterworth** (maximally
  flat), **Chebyshev** (steeper, with ripple), **Bessel** (clean phase).

The workhorse is the **Sallen-Key** stage - one op-amp and two RC pairs make a
second-order (-40 dB/decade) low- or high-pass filter. Cascade two for fourth
order, and so on.

## The op-amp building-block kit

| Block | Made from | Does |
|-------|-----------|------|
| Integrator | feedback capacitor | $V_{out} = -\tfrac{1}{RC}\int V_{in}\,dt$ |
| Differentiator | input capacitor | output ~ $dV_{in}/dt$ |
| Active LPF/HPF/BPF | RC + op-amp | filter **with** gain |
| Instrumentation amp | 3 op-amps | amplify tiny differential sensor signals, reject noise |
| Oscillator | filter + positive feedback | generate sine/square waves |

```matlab
% Sallen-Key low-pass cutoff (equal R, equal C):
R = 10e3; C = 1.6e-9;
fc = 1/(2*pi*R*C)                 % ~10 kHz, second order
```

```python
import numpy as np
R, C = 10e3, 1.6e-9
fc = 1/(2*np.pi*R*C)              # ~10 kHz, second order
```

> **Practical insight:** an **integrator** is also a controller's "I" term and a
> filter's building block - the same op-amp circuit recurs across the Signals,
> Control, and Electronics tracks. Analog computing was literally op-amp
> integrators wired to solve differential equations.

**Next:** when the op-amp leaves the linear region - comparators.
