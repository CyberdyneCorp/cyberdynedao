# Waveguides & microwave components

At high microwave frequencies, ordinary cables get **lossy** (the dielectric and
skin effect eat the signal). The fix: guide the wave inside a hollow metal pipe -
a **waveguide** - where the wave bounces along with very low loss.

## Modes and the cutoff frequency

A waveguide does not support every frequency. Below a **cutoff frequency**
(set by the guide's cross-section, roughly when the width is half a wavelength)
the wave **cannot propagate** - it decays. Above cutoff it travels in distinct
field patterns called **modes** (TE, TM). The dominant rectangular mode has

$$f_c = \frac{c}{2a},$$

where $a$ is the broad-wall width. The guide is a built-in **high-pass filter**.
Slide the width and watch the cutoff move:

```plot
{"title": "Waveguide cutoff frequency vs broad-wall width", "xLabel": "broad-wall width a (mm)", "yLabel": "cutoff frequency (GHz)", "xRange": [5, 50], "yRange": [0, 35], "grid": true, "controls": [{"name": "k", "range": [1, 2], "value": 1, "label": "mode factor"}], "functions": [{"expr": "150*k/x", "label": "fc = c/(2a)"}]}
```

The phase velocity inside a guide actually **exceeds** $c$ (no information moves
faster than light - the group velocity stays below $c$), and it depends on
frequency, so waveguides are **dispersive**.

## The microwave component kit

Lumped resistors and capacitors do not behave at these frequencies, so microwave
engineering uses **distributed** structures:

| Component | Does |
|-----------|------|
| Directional coupler | sample a fraction of the forward/reverse wave |
| Circulator / isolator | route power one way (protects transmitters) |
| Cavity resonator | a high-Q "LC" made of a metal box (filters, oscillators) |
| Magic tee / hybrid | split and combine signals with set phases |
| Attenuator / phase shifter | control amplitude and phase |

```mermaid
flowchart LR
  SRC["microwave source"] --> ISO["isolator (one-way)"] --> WG["waveguide"] --> ANT["antenna / load"]
```

## Where this shows up

Waveguides feed **radar** dishes and **satellite** ground stations, carry the
output of a **microwave oven's** magnetron to the cooking cavity, route signals
inside **5G base stations** and **radio telescopes**, and form the **cavities**
in particle accelerators.

```matlab
c = 3e8; a = 22.86e-3;            % WR-90 X-band guide width
fc = c/(2*a);                     % cutoff ~ 6.56 GHz
```

```python
c, a = 3e8, 22.86e-3
fc = c/(2*a)                      # cutoff ~ 6.56 GHz
```

**Next:** when geometry gets complex - numerical EM and EMC.
