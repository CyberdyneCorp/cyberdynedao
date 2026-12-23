# Sources and detectors for communications

A fiber link needs a **source** to launch light, a **detector** to receive it,
and a **link budget** to prove the photons make it across.

## Sources: LED vs laser diode vs DFB

| Source | Spectrum | Speed | Use |
|--------|----------|-------|-----|
| LED | broad (~50 nm) | low (Mb/s) | cheap, short multimode |
| Fabry-Perot laser | several lines | high | medium links |
| **DFB laser** | one very narrow line | very high | long-haul, DWDM |

The **DFB (distributed feedback) laser** builds a grating into the laser so it
emits a single, ultra-pure wavelength - essential when you pack dozens of
channels at different colors onto one fiber (WDM) and to fight chromatic
dispersion (a narrow source spreads less).

## Detectors: PIN vs APD

- **PIN photodiode:** simple, low-noise, needs a decent signal.
- **APD (avalanche photodiode):** a high reverse bias makes each photo-electron
  trigger an avalanche of more - **internal gain** ($M$ of 10-100x). Great for the
  faintest signals, at the cost of extra noise and a hungry bias supply.

```mermaid
flowchart LR
  DFB["DFB laser source"] --> MOD["modulated data"]
  MOD --> FIB["fiber (loss + dispersion)"]
  FIB --> DET["PIN or APD detector"]
  DET --> AMP["amplifier + decision"]
```

## The link budget

The link budget tallies every gain and loss in **dB** to check the receiver gets
enough power above its **sensitivity**:

$$P_{rx} = P_{tx} - \alpha L - L_{conn} - L_{splice}.$$

The **margin** is $P_{rx}$ minus the receiver sensitivity - keep a few dB spare
for aging and repairs. Slide the launch power and watch where the link crosses the
sensitivity floor:

```plot
{"title": "Received power vs distance (slide launch power), sensitivity = -28 dBm", "xLabel": "distance (km)", "yLabel": "received power (dBm)", "xRange": [0, 120], "yRange": [-40, 5], "grid": true, "controls": [{"name": "Ptx", "range": [-5, 5], "value": 0, "label": "launch power Ptx (dBm)"}], "functions": [{"expr": "Ptx - 0.22*x - 2", "label": "P_rx (0.22 dB/km + 2 dB connectors)"}, {"expr": "0*x - 28", "label": "receiver sensitivity", "color": "#dc2626"}]}
```

Where the blue line drops below the red one, the link fails - that crossover sets
the maximum reach for that launch power.

```matlab
Ptx = 0; alpha = 0.22; L = 80; Lconn = 2;   % dBm, dB/km, km, dB
Prx = Ptx - alpha*L - Lconn;                 % received power dBm
margin = Prx - (-28);                        % vs -28 dBm sensitivity
```

```python
Ptx, alpha, L, Lconn = 0, 0.22, 80, 2
Prx = Ptx - alpha*L - Lconn                  # received power (dBm)
margin = Prx - (-28)                         # margin vs sensitivity
```

> **Real-world hook:** every deployed fiber link - from a data-center patch to a
> transoceanic cable - is signed off with a link budget. DFB + APD pushes
> unrepeatered spans past 100 km; add amplifiers and it spans the planet.

**Next:** how data rides on the light - modulation and detection.
