# The PN junction at equilibrium

Bring a p-type and an n-type region into contact and you get the single most
important structure in electronics. Even with **no battery attached**, physics
builds a field across the boundary -- the foundation of every diode, transistor,
and solar cell.

## What happens the instant they touch

The n-side is crowded with electrons, the p-side with holes, so carriers
**diffuse** across the junction. But the atoms they leave behind are charged
(ionised donors/acceptors), so the n-side near the junction goes **positive** and
the p-side **negative**. That exposed charge is the **depletion region** (or
space-charge region) -- swept clean of mobile carriers -- and it sets up an
electric field that **opposes** further diffusion.

Equilibrium is the standoff where **drift exactly cancels diffusion**, and the
Fermi level is **flat** across the whole device.

```mermaid
flowchart LR
  P["p-side: holes, ionised acceptors (-)"] --- DEP["depletion region (built-in field ->)"]
  DEP --- N["n-side: electrons, ionised donors (+)"]
```

## The built-in potential

The energy bands bend by the **built-in potential** $V_{bi}$ across the depletion
region:

$$V_{bi} = \frac{kT}{q}\,\ln\!\left(\frac{N_A N_D}{n_i^2}\right).$$

For typical silicon doping, $V_{bi} \approx 0.6$ to $0.8$ V. Slide the doping and
watch it climb (it grows only logarithmically):

```plot
{"title": "Built-in potential vs n-side doping (Vbi = Vt ln(Na*Nd/ni^2))", "xLabel": "log10 donor doping Nd (cm^-3)", "yLabel": "Vbi (V)", "xRange": [14, 19], "yRange": [0, 1], "grid": true, "controls": [{"name": "logNa", "range": [14, 19], "value": 16, "label": "log10 acceptor doping Na"}], "functions": [{"expr": "0.02585*ln(pow(10,x)*pow(10,logNa)/100000000000000000000)", "label": "Vbi (V)"}]}
```

(The $10^{20}$ in the denominator is $n_i^2$ with $n_i = 10^{10}$, written out so
the plot compiler accepts it.)

## Depletion width

For a one-sided abrupt junction the depletion region spreads mostly into the
**lightly doped** side. Its width grows with the voltage across it (built-in plus
any reverse bias):

$$W = \sqrt{\frac{2\varepsilon_s}{q}\left(\frac{N_A + N_D}{N_A N_D}\right)(V_{bi} - V)}.$$

Reverse-biasing **widens** $W$; forward-biasing **shrinks** it. That voltage-
dependent width is a voltage-controlled charge -- i.e. a **capacitor** (the
junction capacitance, key to varactors and the next course).

## Real-world hook

The depletion region is the diode's "valve seat," the BJT's base-collector
isolation, the CMOS well isolation, and the light-collecting volume of a
photodiode or solar cell. A reverse-biased junction is also a **radiation
detector** (each particle creates a pulse of carriers in the depletion volume) --
how CCD/CMOS imagers and particle detectors work.

```matlab
kT_q = 0.02585; ni = 1e10; Na = 1e16; Nd = 1e17;
Vbi = kT_q * log(Na*Nd/ni^2);   % ~0.75 V
```

```python
import numpy as np
kT_q, ni, Na, Nd = 0.02585, 1e10, 1e16, 1e17
Vbi = kT_q * np.log(Na*Nd/ni**2)  # ~0.75 V
```

**Next:** see carrier concentration and Fermi-Dirac statistics come alive in code.
