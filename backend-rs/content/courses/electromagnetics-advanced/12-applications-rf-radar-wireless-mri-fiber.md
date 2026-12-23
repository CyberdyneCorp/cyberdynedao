# Applications: RF, radar, wireless, MRI & fiber

Everything in this track - static fields, Maxwell's equations, waves,
transmission lines, antennas - comes together in the systems that define modern
life. Here is the throughline, application by application.

## Wireless communication (Wi-Fi, cellular, 5G)

A transmitter matches its power amplifier to an **antenna** (transmission-line
and Smith-chart matching), which launches a **wave** (Maxwell) that spreads by
the **Friis** law and is captured by a receive antenna. **5G** uses **phased
arrays** to steer narrow beams (antenna directivity) at millimeter waves, where
**waveguide**-like structures and careful **EMC** are essential.

## Radar

Send a pulse, listen for the echo. Range comes from the round-trip time
($R = c\,\Delta t/2$), and speed from the **Doppler** frequency shift. The
returned power follows the radar equation, which falls off as $1/R^4$ (out **and**
back) - far steeper than a one-way link. Slide the target size:

```plot
{"title": "Radar return power falls as 1/R^4 (slide target cross-section)", "xLabel": "range R (km)", "yLabel": "relative echo power", "xRange": [1, 20], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "sigma", "range": [0.2, 2], "value": 1, "label": "radar cross-section (relative)"}], "functions": [{"expr": "sigma/(x^4)", "label": "Pr ~ sigma / R^4"}]}
```

This is why **stealth** aircraft shape and coat their surfaces to shrink $\sigma$,
and why long-range radars need huge antennas and power.

## MRI

A **magnetic resonance imaging** scanner is applied electromagnetics end to end:
a huge static $B_0$ (1.5-7 T superconducting magnet) aligns proton spins;
**gradient coils** add position-dependent fields; an **RF coil** (an antenna at
the Larmor frequency $f = \gamma B_0$, ~64 MHz at 1.5 T) tips the spins and then
receives the faint re-radiated signal. The Larmor frequency scales linearly with
field:

```plot
{"title": "MRI Larmor frequency vs magnet field (slide gyromagnetic ratio)", "xLabel": "magnet field B0 (tesla)", "yLabel": "Larmor frequency (MHz)", "xRange": [0.5, 7], "yRange": [0, 320], "grid": true, "controls": [{"name": "g", "range": [30, 50], "value": 42.58, "label": "gamma (MHz/T)"}], "functions": [{"expr": "g*x", "label": "f = gamma * B0"}]}
```

## Fiber optics

Light (an EM wave at ~200 THz) is trapped by **total internal reflection**
(the Intermediate reflection lesson) in a glass core of slightly higher index
than its cladding. Modern fiber loses only ~0.2 dB/km, carrying terabits across
oceans - the backbone of the internet.

```mermaid
flowchart LR
  STATIC["static fields"] --> MAXWELL["Maxwell's equations"]
  MAXWELL --> WAVES["EM waves"]
  WAVES --> LINES["transmission lines + antennas"]
  LINES --> APPS["RF, radar, 5G, MRI, fiber, radio astronomy"]
```

## More fields where this lives

- **Radio astronomy** - giant dishes and arrays (VLA, ALMA) detect faint cosmic
  EM waves.
- **Microwave heating** - ovens, industrial drying, medical ablation.
- **Wireless power** - resonant inductive coupling (the Basics induction lesson).
- **Particle accelerators** - RF cavities and waveguides push charged beams.

## The throughline

Charge makes fields (Coulomb, Gauss); moving charge makes magnetism
(Biot-Savart, Ampere); changing fields make each other and propagate as waves
(Maxwell); we guide, match, radiate, and receive those waves (lines, Smith chart,
antennas); and we simulate and shield the whole thing (numerical EM, EMC). Four
equations - and an entire technological civilization.

```matlab
gamma = 42.58e6; B0 = 1.5;
f_larmor = gamma*B0;              % MRI RF frequency ~ 63.9 MHz
c = 3e8; dt = 100e-6;
R = c*dt/2;                       % radar range from echo delay (m)
```

```python
gamma, B0 = 42.58e6, 1.5
f_larmor = gamma*B0               # ~63.9 MHz
c, dt = 3e8, 100e-6
R = c*dt/2                        # radar range (m)
```

That is the whole arc, from a single electron's field to a transcontinental
fiber link. The components and frequencies change; Maxwell's four equations
never do.
