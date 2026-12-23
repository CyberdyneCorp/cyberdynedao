# LEDs and electroluminescence

A **light-emitting diode (LED)** is a PN-junction diode that emits light when
current flows through it - **electroluminescence**. It is the inverse of a solar
cell: electricity in, light out.

## The PN junction as an emitter

In a forward-biased PN junction, electrons and holes are pushed together and
**recombine**. In the right semiconductor (a *direct-bandgap* material like
gallium arsenide or gallium nitride), each recombination releases a photon whose
energy equals the material's **bandgap** $E_g$:

$$E_{photon} = E_g = \frac{h c}{\lambda} \;\Rightarrow\; \lambda \approx \frac{1240}{E_g(\text{eV})}\ \text{nm}.$$

So the **bandgap sets the color**. A wider gap gives a bluer photon; a narrower
gap gives red or infrared. Slide the bandgap to see the emission wavelength move
across the spectrum:

```plot
{"title": "LED color from bandgap: lambda(nm) = 1240 / Eg(eV)", "xLabel": "bandgap Eg (eV)", "yLabel": "emission wavelength (nm)", "xRange": [1, 3.5], "yRange": [300, 1300], "grid": true, "controls": [{"name": "Eg", "range": [1.1, 3.2], "value": 1.9, "label": "bandgap Eg (eV)"}], "functions": [{"expr": "1240/x", "label": "lambda(Eg)"}], "points": [{"xExpr": "Eg", "yExpr": "1240/Eg", "label": "selected", "color": "#dc2626", "size": 7}]}
```

| Material | Bandgap | Color |
|----------|---------|-------|
| AlGaInP | ~1.9 eV | red |
| GaP | ~2.2 eV | green |
| InGaN | ~2.7 eV | blue |
| InGaN + phosphor | mixed | white |

## Efficiency and the diode curve

Like any diode, an LED has a forward voltage knee (about 1.8 V for red, 3.2 V for
blue) and current grows steeply past it. You **never** drive an LED from a
voltage source - you set the current with a **series resistor** or a current
driver, because a tiny voltage change makes a huge current change.

```plot
{"title": "LED current vs forward voltage (exponential knee)", "xLabel": "forward voltage (V)", "yLabel": "current (mA)", "xRange": [0, 3.5], "yRange": [0, 40], "grid": true, "functions": [{"expr": "max(0, 5*exp((x-2.8)/0.13))", "label": "blue LED current"}]}
```

Modern white LEDs reach over 150 lumens per watt - far beyond incandescent bulbs
(~15) - which is why they took over lighting. **External quantum efficiency**
(photons out per electron in) and **luminous efficacy** are the figures of merit.

```matlab
Vsupply = 5; Vled = 2.0; Iled = 0.015;   % red LED at 15 mA
Rseries = (Vsupply - Vled)/Iled;          % current-limiting resistor ~200 ohm
```

```python
Vsupply, Vled, Iled = 5, 2.0, 0.015       # red LED at 15 mA
Rseries = (Vsupply - Vled)/Iled           # ~200 ohm
```

> **Real-world hook:** LEDs light your home, backlight every phone and TV, signal
> in fiber links, and the invisible infrared LED in your remote talks to your TV.
> Blue LEDs (Nobel Prize, 2014) unlocked white lighting and full-color displays.

**Next:** running the diode in reverse - photodetectors.
