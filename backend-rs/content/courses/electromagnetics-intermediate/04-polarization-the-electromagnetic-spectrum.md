# Polarization & the electromagnetic spectrum

A plane wave's $\vec{E}$ points in a definite direction perpendicular to travel.
That direction - and how it evolves in time - is the **polarization**.

## Three polarization states

- **Linear** - $\vec{E}$ oscillates along one fixed line.
- **Circular** - $\vec{E}$ rotates at constant magnitude (two equal linear
  components 90 degrees out of phase).
- **Elliptical** - the general case.

Trace the tip of the $\vec{E}$ vector over one cycle. Slide the phase between the
two components and watch a line become a circle become an ellipse:

```plot
{"title": "Polarization: tip of E vector over one cycle (slide phase)", "xLabel": "Ex", "yLabel": "Ey", "xRange": [-1.4, 1.4], "yRange": [-1.4, 1.4], "grid": true, "controls": [{"name": "p", "range": [0, 3.1416], "value": 1.5708, "label": "phase delta (rad)"}], "parametric": [{"x": "cos(t)", "y": "cos(t - p)", "range": [0, 6.2832], "label": "E tip (line -> circle -> ellipse)"}]}
```

A **polarizer** transmits only one linear direction; Malus's law gives the
throughput as $I = I_0\cos^2\theta$:

```plot
{"title": "Malus's law: a polarizer passes I0 cos^2(angle)", "xLabel": "angle between polarizer axes (deg)", "yLabel": "transmitted fraction", "xRange": [0, 180], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "cos(rad(x))^2", "label": "I / I0"}]}
```

## The electromagnetic spectrum

All EM waves are the same physics; only the frequency (and wavelength) differ:

```mermaid
flowchart LR
  RADIO["radio kHz-GHz"] --> MICRO["microwave"] --> IR["infrared"] --> VIS["visible"] --> UV["UV"] --> XRAY["X-ray"] --> GAMMA["gamma"]
```

| Band | Frequency | Use |
|------|-----------|-----|
| Radio | kHz - GHz | broadcast, Wi-Fi, cell |
| Microwave | 1 - 100 GHz | radar, ovens, satellite |
| Infrared | THz | heat, night vision, remotes |
| Visible | ~400-790 THz | sight, displays |
| X-ray / gamma | PHz+ | imaging, sterilization |

## Where this shows up

Polarized **sunglasses** block horizontally polarized glare; **LCD** screens
switch polarization to make pixels; **3D cinema** uses circular polarization per
eye; **radar** and **satellite** links reuse frequencies on orthogonal
polarizations to double capacity.

```matlab
theta = 30;               % degrees between polarizers
I = cosd(theta)^2;        % Malus's law -> 0.75
```

```python
import numpy as np
theta = np.deg2rad(30)
I = np.cos(theta)**2      # Malus's law -> 0.75
```

**Next:** how much power a wave carries - the Poynting vector.
