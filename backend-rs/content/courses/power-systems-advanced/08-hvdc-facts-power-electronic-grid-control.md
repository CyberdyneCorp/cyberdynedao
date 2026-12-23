# HVDC & FACTS: power-electronic grid control

High-power semiconductors let us control the grid in ways spinning machines never
could. Two families dominate: **HVDC** for moving bulk power, and **FACTS** for
controlling AC flow.

## HVDC: high-voltage DC transmission

Convert AC to DC at one end, send it as DC, convert back at the other. Why bother?

- **No charging current** over long distances - the killer for long **undersea
  cables** (AC cable capacitance would consume all the capacity).
- **Lower losses** over very long overhead lines (break-even ~600-800 km).
- **Asynchronous tie** - link two grids running at different frequencies or out of
  phase (e.g. 50 Hz to 60 Hz), which AC simply cannot do.
- **Fully controllable power** - you command the exact MW, instantly.

Below the break-even distance AC wins (converter stations are expensive); above
it, DC's lower per-km loss pays off. Slide the converter cost and watch the
break-even distance move:

```plot
{"title": "HVDC vs AC total cost vs distance (slide converter cost)", "xLabel": "line distance (km)", "yLabel": "relative total cost", "xRange": [0, 1500], "yRange": [0, 4], "grid": true, "controls": [{"name": "conv", "range": [0.5, 2], "value": 1, "label": "HVDC converter cost"}], "functions": [{"expr": "0.5 + 0.0022*x", "label": "AC cost", "color": "#dc2626"}, {"expr": "conv + 0.0009*x", "label": "HVDC cost", "color": "#16a34a"}]}
```

## FACTS: flexible AC transmission systems

FACTS devices inject controllable reactive power or voltage into an AC line to
steer flow and stabilize voltage - far faster than mechanical switches:

| Device | Acts like | Controls |
|--------|-----------|----------|
| **SVC** | switched reactor/capacitor | bus voltage (var) |
| **STATCOM** | controllable current source | voltage, very fast, works at low V |
| **TCSC** | variable series capacitor | line impedance -> power flow |
| **UPFC** | combined series+shunt | voltage, angle, and flow together |

By electronically adjusting reactance, voltage, or angle, FACTS push power onto
under-used lines and damp oscillations - getting more out of existing corridors
without building new lines.

```mermaid
flowchart LR
  GRIDA["AC grid A"] --> RECT["AC to DC converter"]
  RECT --> DC["HVDC link"]
  DC --> INV["DC to AC converter"]
  INV --> GRIDB["AC grid B (any frequency)"]
```

## Real-world example

China's longest **UHVDC** lines carry many gigawatts over 2000+ km from inland
hydro and wind to coastal cities. Europe's offshore wind comes ashore via HVDC
cables. STATCOMs stabilize voltage at weak grid points and at large wind farms to
meet grid codes. **Back-to-back HVDC** ties stitch together the otherwise
asynchronous interconnections of North America.

```matlab
ac = 0.5 + 0.0022*1200;            % AC cost at 1200 km
hvdc = 1.0 + 0.0009*1200;          % HVDC cost at 1200 km (cheaper long-haul)
```

```python
ac = 0.5 + 0.0022*1200             # AC cost at 1200 km
hvdc = 1.0 + 0.0009*1200           # HVDC cost at 1200 km
```

**Next:** the digital, distributed grid of the future.
