# Fiber loss and dispersion

Two effects limit how far and how fast a fiber can carry data: the signal gets
**weaker** (loss) and the pulses **smear out** (dispersion).

## Attenuation and the transmission windows

Power falls **exponentially** with distance, quoted in **dB per km**:

$$P(L) = P_0\,10^{-\alpha L / 10}.$$

Loss depends strongly on wavelength. Modern silica fiber has famous low-loss
**windows**, with the best around **1550 nm** (~0.2 dB/km) - which is why long-haul
systems live there. Slide the loss coefficient and see how far the signal
survives:

```plot
{"title": "Optical power vs distance (slide fiber loss)", "xLabel": "distance (km)", "yLabel": "power (fraction of input)", "xRange": [0, 100], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "alpha", "range": [0.15, 1.0], "value": 0.2, "label": "loss alpha (dB/km)"}], "functions": [{"expr": "10^(-alpha*x/10)", "label": "P(L)/P0"}]}
```

```mermaid
flowchart LR
  TX["transmitter P0"] --> F1["fiber: -0.2 dB/km"]
  F1 --> SP["splices/connectors loss"]
  SP --> RX["receiver Prx"]
```

## Dispersion: pulses spread in time

Even with plenty of power, pulses **broaden** as they travel and eventually
overlap, garbling the data. Two main kinds:

- **Modal dispersion** (multimode only): different modes take different paths and
  times. Killed by going single-mode or graded-index.
- **Chromatic dispersion:** different wavelengths travel at slightly different
  speeds, so a real (non-monochromatic) pulse spreads. Measured in
  $\text{ps}/(\text{nm}\cdot\text{km})$.

Pulse spreading grows with distance and source linewidth
($\Delta t = D \cdot L \cdot \Delta\lambda$). Slide the dispersion parameter:

```plot
{"title": "Pulse broadening vs distance (slide chromatic dispersion D)", "xLabel": "distance (km)", "yLabel": "pulse spread (ps)", "xRange": [0, 100], "yRange": [0, 200], "grid": true, "controls": [{"name": "D", "range": [1, 20], "value": 17, "label": "D (ps/(nm*km)), dlambda=0.1 nm"}], "functions": [{"expr": "D*x*0.1", "label": "delta_t = D*L*dlambda"}]}
```

## The bandwidth-distance product

The fundamental trade-off: you can send fast *or* far, but their product is
roughly fixed. A fiber rated at $500\ \text{MHz}\cdot\text{km}$ carries 500 MHz
over 1 km, or 250 MHz over 2 km. This single number captures a fiber's
information-carrying capacity.

```matlab
alpha = 0.2; L = 80;              % dB/km, km
P_frac = 10^(-alpha*L/10);        % fraction of power surviving 80 km
D = 17; dlam = 0.1;               % ps/(nm km), source linewidth nm
spread_ps = D*L*dlam;             % pulse broadening
```

```python
alpha, L = 0.2, 80
P_frac = 10**(-alpha*L/10)        # power surviving 80 km
D, dlam = 17, 0.1
spread_ps = D*L*dlam              # pulse broadening (ps)
```

> **Real-world hook:** the 1550 nm window plus erbium amplifiers (later lesson)
> are why a single fiber crosses an ocean. Dispersion is why old multimode links
> are slow, and why long-haul uses dispersion-compensating fiber and coherent DSP.

**Next:** the lasers, diodes and detectors that drive a real link.
