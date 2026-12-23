# Integrated photonics and silicon photonics

Just as electronics moved from discrete transistors to integrated circuits,
photonics is moving onto **chips**. **Photonic integrated circuits (PICs)** route
and process light in micron-scale **waveguides** etched into a substrate.

## Silicon photonics

**Silicon photonics** builds optical circuits in the same CMOS foundries that make
processors. Silicon's high index ($n \approx 3.5$) confines light tightly, so
waveguides and devices shrink to microns - and you get optics and electronics on
one wafer at scale. (Silicon cannot emit light efficiently, so lasers are bonded
on from III-V materials, but everything else integrates.)

## On-chip building blocks

| Device | Made from | Does |
|--------|-----------|------|
| Waveguide | etched silicon strip | route light on chip |
| Directional coupler | two close waveguides | split/combine |
| **Ring resonator** | looped waveguide | wavelength filter, modulator, sensor |
| Mach-Zehnder modulator | split-phase-recombine | encode data |
| Grating coupler | periodic etch | get light on/off the chip |

## The ring resonator

A **ring resonator** is a loop of waveguide coupled to a straight bus. Wavelengths
whose round-trip equals a whole number of wavelengths build up **resonance** and
are dropped from the bus, producing sharp periodic notches in transmission. Their
spacing is the **free spectral range (FSR)**. Slide the coupling and watch the
notches deepen:

```plot
{"title": "Ring resonator transmission (slide coupling depth)", "xLabel": "detuning (round-trip phase, rad)", "yLabel": "bus transmission", "xRange": [0, 12.566], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "k", "range": [0.1, 0.95], "value": 0.6, "label": "coupling depth"}], "functions": [{"expr": "1 - k/(1 + 8*sin(x/2)^2)", "label": "transmission notches"}]}
```

A heater or a charge-injection junction shifts the ring's index, moving the
resonance - that is a compact, low-power **modulator** or **tunable filter**. Its
through-port transmission swings as you tune it:

```plot
{"title": "Ring modulator: transmission shifts as you tune the resonance", "xLabel": "wavelength detuning (a.u.)", "yLabel": "transmission", "xRange": [-3, 3], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "shift", "range": [-2, 2], "value": 0, "label": "applied tuning (volts -> shift)"}], "functions": [{"expr": "1 - 0.9/(1 + 9*(x - shift)^2)", "label": "through-port"}]}
```

```mermaid
flowchart LR
  IN["bus input"] --> COUP["coupling region"]
  COUP --> RING["ring (resonant loop)"]
  RING --> COUP
  COUP --> OUT["bus output (notched)"]
```

```matlab
n_eff = 2.4; R_um = 10;           % effective index, ring radius (um)
L = 2*pi*R_um*1e-6;               % round-trip length
lam = 1550e-9;
FSR = lam^2/(n_eff*L);            % free spectral range (m)
```

```python
import numpy as np
n_eff, R_um = 2.4, 10             # eff. index, radius (um)
L = 2*np.pi*R_um*1e-6             # round-trip length (m)
lam = 1550e-9
FSR = lam**2/(n_eff*L)            # free spectral range (m)
```

> **Real-world hook:** silicon-photonic transceivers move data inside data centers
> and between AI accelerators; co-packaged optics put fiber right next to the
> switch chip. Ring resonators also make ultra-sensitive biosensors.

**Next:** light into electricity at scale - solar cells.
