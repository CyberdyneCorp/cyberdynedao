# Photodetectors and the photoelectric effect

A **photodetector** does the opposite of an LED: light in, electricity out. The
foundation is the **photoelectric effect** - a photon with enough energy frees an
electron. Einstein explained it in 1905 (his Nobel work), proving light comes in
quantized packets.

## The photodiode

Shine light on a reverse-biased PN junction and absorbed photons create
**electron-hole pairs**; the junction's field sweeps them out as a measurable
**photocurrent**. The photon must carry at least the bandgap energy
($\lambda < hc/E_g$), so each detector material has a **cutoff wavelength**:
silicon detects visible to ~1100 nm, while fiber comms at 1550 nm needs
**InGaAs**.

## PIN photodiode

The workhorse is the **PIN** photodiode - an intrinsic (undoped) layer is
sandwiched between P and N regions. That wide depletion region absorbs more light
and responds **fast**, which is why PINs dominate optical receivers.

```mermaid
flowchart LR
  PH["incoming photons"] --> ABS["absorbed in intrinsic layer"]
  ABS --> EHP["electron-hole pairs created"]
  EHP --> FIELD["swept out by junction field"]
  FIELD --> I["photocurrent out"]
```

## Responsivity

The key spec is **responsivity** $R$ - amps of photocurrent per watt of light:

$$R = \frac{I_{photo}}{P_{optical}} = \frac{\eta\, q\, \lambda}{h c},$$

where $\eta$ is the quantum efficiency. Responsivity **rises with wavelength**
(longer-wavelength photons are more numerous per watt) until it falls off a cliff
at the cutoff. Slide the quantum efficiency:

```plot
{"title": "Photodiode responsivity vs wavelength (slide quantum efficiency)", "xLabel": "wavelength (nm)", "yLabel": "responsivity (A/W)", "xRange": [400, 1100], "yRange": [0, 1], "grid": true, "controls": [{"name": "eta", "range": [0.4, 1.0], "value": 0.8, "label": "quantum efficiency"}], "functions": [{"expr": "eta*x/1240*(x<1050)", "label": "R = eta*q*lambda/hc"}]}
```

The ideal line $R = \eta\lambda/1240$ (A/W, $\lambda$ in nm) shows responsivity
climbing linearly until the material's cutoff drops it to zero.

```matlab
q = 1.602e-19; h = 6.626e-34; c = 3e8;
eta = 0.8; lam = 850e-9;
R = eta*q*lam/(h*c);          % responsivity ~0.55 A/W
Iphoto = R * 1e-6;            % 1 uW of light -> photocurrent
```

```python
q, h, c = 1.602e-19, 6.626e-34, 3e8
eta, lam = 0.8, 850e-9
R = eta*q*lam/(h*c)           # ~0.55 A/W
Iphoto = R * 1e-6            # 1 uW of light
```

> **Real-world hook:** photodiodes are the eyes of optical communication, the
> sensor in every digital camera (millions of them), the receiver in your TV
> remote, and the cell in a solar panel. Avalanche photodiodes (next course) add
> internal gain for the faintest signals.

**Next:** the most coherent light source of all - the laser.
