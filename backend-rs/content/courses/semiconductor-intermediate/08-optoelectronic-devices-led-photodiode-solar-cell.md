# Optoelectronic devices: LED, photodiode & solar cell

The PN junction also connects electricity and **light**. Run carriers and photons
together and you get LEDs, photodiodes, and solar cells -- the same junction, used
in different quadrants of its I-V curve.

## Photon energy meets the bandgap

A photon is absorbed only if it carries at least the bandgap energy; an emitted
photon carries about the bandgap energy:

$$E_{photon} = h\nu = \frac{hc}{\lambda} \approx E_g, \qquad \lambda(\mu m) \approx \frac{1.24}{E_g(\text{eV})}.$$

So the gap sets the colour. Slide the bandgap and read off the wavelength
(everything left of visible is infrared, right is ultraviolet):

```plot
{"title": "Emission/absorption wavelength vs bandgap: lambda = 1.24/Eg", "xLabel": "bandgap Eg (eV)", "yLabel": "wavelength (um)", "xRange": [0.5, 3.5], "yRange": [0, 2.5], "grid": true, "functions": [{"expr": "1.24/x", "label": "lambda (um)"}], "points": [{"x": 1.42, "y": 0.873, "label": "GaAs (near-IR)", "color": "#dc2626", "size": 7}, {"x": 2.25, "y": 0.551, "label": "green", "color": "#16a34a", "size": 7}]}
```

## The three devices

- **LED** -- forward-biased **direct-bandgap** material (GaAs, GaN, InGaN);
  injected carriers recombine **radiatively**, emitting photons. Silicon is an
  *indirect* gap -- it recombines without light, which is why LEDs are not silicon.
- **Photodiode** -- reverse-biased; incoming photons generate carriers in the
  depletion region, producing a photocurrent proportional to light intensity. Fast
  and linear: optical receivers, light meters, barcode scanners.
- **Solar cell** -- a large photodiode operated **without** bias, in the
  power-generating (fourth) quadrant: light delivers both a current and a voltage.

## The solar cell I-V and the maximum power point

A solar cell's current is the diode equation **minus** the photogenerated current:

$$I = I_S\left(e^{V/V_T} - 1\right) - I_{ph}.$$

The illuminated curve dips into the power-generating region; the
**maximum-power-point** (MPP) is the knee, tracked by every solar inverter:

```plot
{"title": "Solar cell I-V under illumination (slide photocurrent / sunlight)", "xLabel": "cell voltage V (V)", "yLabel": "current (A), generating = negative", "xRange": [0, 0.7], "yRange": [-4, 1], "grid": true, "controls": [{"name": "Iph", "range": [1, 4], "value": 3, "label": "photocurrent Iph (A, ~sunlight)"}], "functions": [{"expr": "0.000000001*(exp(x/0.02585) - 1) - Iph", "label": "I = Is(exp(V/Vt)-1) - Iph"}]}
```

The useful corners are the **short-circuit current** $I_{SC}$ (at $V=0$) and the
**open-circuit voltage** $V_{OC}$ (where $I=0$); their product times the **fill
factor** is the output power.

## Real-world hook

LEDs (lighting, displays, lidar), laser diodes (fiber optics, Blu-ray), photodiodes
and avalanche photodiodes (optical comms, medical imaging), CMOS image sensors
(every phone camera), and photovoltaics (rooftop to grid scale) -- a multi-hundred-
billion-dollar industry built on this one junction.

```matlab
Is = 1e-9; Vt = 0.02585; Iph = 3; V = 0.5;
I = Is*(exp(V/Vt) - 1) - Iph;   % solar cell current (A)
```

```python
import numpy as np
Is, Vt, Iph, V = 1e-9, 0.02585, 3, 0.5
I = Is*(np.exp(V/Vt) - 1) - Iph  # solar cell current
```

**Next:** plot real device I-V curves from these equations.
