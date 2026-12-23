# Crystal structure & energy bands

A semiconductor is a **crystal**: atoms locked in a repeating lattice. Silicon,
the workhorse, sits in a **diamond cubic** lattice -- each atom shares four
covalent bonds with its neighbours. That perfect periodicity is what gives rise
to **energy bands**.

## From isolated atoms to bands

In a single atom electrons occupy sharp energy levels. Bring $10^{22}$ atoms per
cubic centimetre together and those levels split and smear into continuous
**bands** separated by **forbidden gaps**. The two that matter:

- the **valence band** -- the highest band that is full at absolute zero,
- the **conduction band** -- the next band up, empty at absolute zero,

separated by the **bandgap** $E_g$ (in electron-volts). An electron must gain at
least $E_g$ to jump the gap and become free to carry current.

$$E_g(\text{Si}) \approx 1.12\ \text{eV}, \qquad E_g(\text{GaAs}) \approx 1.42\ \text{eV}.$$

## Conductor vs insulator vs semiconductor

The size of the gap decides everything:

| Material | Bandgap $E_g$ | At room temperature |
|----------|---------------|---------------------|
| Conductor (metal) | none (bands overlap) | swarming with free electrons |
| Semiconductor (Si) | ~1.1 eV | a few carriers, tunable by 12 orders |
| Insulator (SiO2) | ~9 eV | essentially no free carriers |

```mermaid
flowchart TB
  subgraph Conductor
    C1["conduction band"] --- C2["valence band (overlap)"]
  end
  subgraph Semiconductor
    S1["conduction band"]
    S2["valence band"]
    S1 -. "small gap ~1 eV" .- S2
  end
  subgraph Insulator
    I1["conduction band"]
    I2["valence band"]
    I1 -. "large gap ~9 eV" .- I2
  end
```

The magic of a semiconductor is that ~1 eV is *just* climbable: heat, light, or
doping can move its conductivity across a huge range. That tunability is why we
build transistors from silicon and not from copper or glass.

## Carriers come in two flavours

Excite an electron across the gap and you leave behind an empty bond -- a
**hole** -- which behaves like a mobile positive charge. Current in a
semiconductor is carried by **both** electrons (in the conduction band) and holes
(in the valence band). Almost no carriers are thermally generated unless the
material is warm enough; the population grows steeply with temperature:

```plot
{"title": "Thermal carrier population vs temperature (Boltzmann factor, slide gap)", "xLabel": "temperature T (K)", "yLabel": "relative carrier population", "xRange": [200, 600], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "Eg", "range": [0.5, 2], "value": 1.12, "label": "bandgap Eg (eV)"}], "functions": [{"expr": "exp(-Eg*5800/T)/exp(-Eg*5800/600)", "label": "exp(-Eg/2kT), normalized"}]}
```

(The $5800$ here is $1/(2k_B)$ in eV/K rescaled so the curve is visible -- the
real physics is the $\exp(-E_g/2k_BT)$ Boltzmann factor.)

## Real-world hook

The same band picture explains **why a solar cell needs ~1.1-1.5 eV** (to match
sunlight), **why an LED's colour is set by $E_g$** (photon energy ~ gap), and
**why diamond and SiC make great high-voltage insulating-then-switching power
devices** (wide gap = high breakdown field).

```matlab
Eg = 1.12;                 % silicon bandgap (eV)
kT = 0.02585;              % thermal energy at 300 K (eV)
ratio = exp(-Eg/(2*kT));   % ~ relative intrinsic carrier factor
```

```python
import numpy as np
Eg = 1.12                  # silicon bandgap (eV)
kT = 0.02585               # thermal energy at 300 K (eV)
ratio = np.exp(-Eg/(2*kT)) # ~ relative intrinsic carrier factor
```

**Next:** filling those bands on purpose -- doping.
