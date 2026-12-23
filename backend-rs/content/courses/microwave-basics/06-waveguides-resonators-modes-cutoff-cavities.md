# Waveguides & resonators: modes, cutoff & cavities

Above a few GHz, ordinary coax gets lossy and lossy fast. A **waveguide** - a
hollow metal pipe - carries microwave energy with very low loss by guiding the
electromagnetic fields inside it. There is no center conductor; the walls do all
the guiding.

## Modes and cutoff

A waveguide supports discrete field patterns called **modes**: **TE** (transverse
electric, no $E$ along the axis) and **TM** (transverse magnetic). Each mode only
propagates **above** a **cutoff frequency** set by the guide dimensions. For a
rectangular guide of width $a$, the dominant $TE_{10}$ mode has

$$f_c = \frac{c}{2a}.$$

Below cutoff the mode is **evanescent** - it decays instead of propagating. The
**guide wavelength** stretches as you approach cutoff:

$$\lambda_g = \frac{\lambda}{\sqrt{1 - (f_c/f)^2}}.$$

Watch $\lambda_g$ shoot to infinity as $f \to f_c$:

```plot
{"title": "Guide wavelength stretches near cutoff (slide cutoff fc)", "xLabel": "frequency f (GHz)", "yLabel": "lambda_g / lambda (free space)", "xRange": [2, 12], "yRange": [0, 6], "grid": true, "controls": [{"name": "fc", "range": [2, 8], "value": 4, "label": "cutoff fc (GHz)"}], "functions": [{"expr": "(x>fc)/sqrt(1 - (fc/x)*(fc/x))", "label": "lambda_g / lambda"}]}
```

## Cavity resonators

Cap both ends of a waveguide section and trapped waves bounce back and forth,
resonating at frequencies where the length is a multiple of half a guide
wavelength. A **cavity resonator** is the microwave version of an LC tank, but
with a far higher **Q** (thousands to hundreds of thousands) because the only
loss is in the conducting walls.

```mermaid
flowchart LR
  IN["microwave power"] --> WG["waveguide (f > fc propagates)"]
  WG --> CAV["closed cavity = high-Q resonator"]
  CAV --> OUT["sharp resonance"]
```

## Real applications

- **Radar** systems and satellite uplinks use waveguide runs for their low loss
  at high power.
- **Microwave ovens**: a waveguide carries 2.45 GHz from the magnetron to the
  cooking cavity (itself a resonator).
- **Cavity filters** in cellular base stations select one band with very sharp
  skirts.
- **Particle accelerators** use superconducting RF cavities with enormous Q.

```matlab
c = 3e8; a = 0.02286;              % WR-90 X-band guide, a = 22.86 mm
fc = c/(2*a)                       % TE10 cutoff ~ 6.56 GHz
f = 10e9;
lambda_g = (c/f)/sqrt(1 - (fc/f)^2);
```

```python
c, a = 3e8, 0.02286               # WR-90 X-band, a = 22.86 mm
fc = c/(2*a)                      # TE10 cutoff ~ 6.56 GHz
f = 10e9
lambda_g = (c/f)/np.sqrt(1 - (fc/f)**2)
```

> **Practical insight:** waveguide is bulky and band-limited (one waveguide size
> per frequency band, e.g. WR-90 for X-band), but unbeatable for low loss and high
> power. You pick waveguide vs coax vs microstrip by frequency, power, and size.

**Next:** the components and the language - connectors, dB, couplers.
