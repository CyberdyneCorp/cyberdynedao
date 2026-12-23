# Optical components: couplers, WDM, isolators and EDFAs

Between the transmitter and receiver sits a toolbox of optical components that
split, combine, steer, protect and amplify light - all without converting it back
to electricity.

## Couplers and splitters

A **coupler** splits one fiber's light into several (or combines several into
one) - the basis of **passive optical networks (PON)** that fan one fiber out to
many homes. A 1:2 coupler nominally halves the power (a 3 dB loss each way).

## WDM: many colors, one fiber

**Wavelength-division multiplexing (WDM)** sends many independent channels at
**different wavelengths** down a single fiber, multiplying its capacity. A
multiplexer combines the colors; a demultiplexer separates them.

```mermaid
flowchart LR
  L1["laser 1550.1 nm"] --> MUX["WDM mux"]
  L2["laser 1550.9 nm"] --> MUX
  L3["laser 1551.7 nm"] --> MUX
  MUX --> FIB["one fiber, many colors"]
  FIB --> DEMUX["WDM demux"]
  DEMUX --> R1["rx 1"]
  DEMUX --> R2["rx 2"]
  DEMUX --> R3["rx 3"]
```

## Isolators and circulators

An **optical isolator** is a one-way valve for light: it passes the forward beam
and blocks reflections that would otherwise destabilize a laser. A **circulator**
routes light port-to-port in a fixed cycle, used in amplifiers and sensing.

## The EDFA: amplifying light directly

The breakthrough that made long-haul WDM practical is the **erbium-doped fiber
amplifier (EDFA)**. A length of fiber doped with erbium ions is **pumped** by a
980 or 1480 nm laser, creating a population inversion; signal photons passing
through trigger stimulated emission and are **amplified in the optical domain** -
no conversion to electricity. It boosts **all WDM channels at once** across the
1550 nm band, typically 20-30 dB of gain.

The amplified signal grows exponentially through the doped fiber until the pump
saturates. Slide the per-metre gain and watch the output build:

```plot
{"title": "EDFA signal gain along the doped fiber (slide gain coefficient)", "xLabel": "doped fiber length (m)", "yLabel": "signal power (relative)", "xRange": [0, 12], "yRange": [0, 100], "grid": true, "controls": [{"name": "g", "range": [0.1, 0.6], "value": 0.35, "label": "gain coefficient (per m)"}], "functions": [{"expr": "exp(g*x)", "label": "P(z)/P_in (small-signal)"}]}
```

```matlab
gain_dB = 25; Pin_dBm = -20;      % EDFA gain, input
Pout_dBm = Pin_dBm + gain_dB;     % +5 dBm out
NF_dB = 5;                        % typical noise figure
```

```python
gain_dB, Pin_dBm = 25, -20        # EDFA gain, input power
Pout_dBm = Pin_dBm + gain_dB      # +5 dBm
NF_dB = 5                         # typical noise figure
```

> **Real-world hook:** EDFAs spaced every ~80-100 km are why undersea cables span
> oceans without electrical repeaters; WDM + EDFA multiplies one fiber into
> terabits per second. Couplers fan PON fiber to entire neighborhoods.

**Next:** put loss, dispersion and the link budget together in code.
