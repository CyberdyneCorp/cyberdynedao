# Thermal design of boards

Every watt a part dissipates becomes **heat** that must escape, or the part
overheats and fails. On a PCB the copper is both your conductor and your primary
**heatsink**.

## The thermal Ohm's law

Heat flow is exactly analogous to current: temperature difference drives heat
through a **thermal resistance** $\theta$ (in C/W):

$$\Delta T = P\,\theta_{ja}, \qquad T_{junction} = T_{ambient} + P\,\theta_{ja}.$$

$\theta_{ja}$ (junction-to-ambient) is the total resistance from the chip's silicon
to the surrounding air. Lower it and the part runs cooler. As dissipated power
rises, junction temperature climbs linearly - and you must stay under the part's
limit (often 125 C or 150 C). Slide the thermal resistance:

```plot
{"title": "Junction temperature vs power (Tamb=25), slide theta_ja", "xLabel": "dissipated power (W)", "yLabel": "junction temperature (C)", "xRange": [0, 5], "yRange": [0, 160], "grid": true, "controls": [{"name": "theta", "range": [10, 60], "value": 40, "label": "theta_ja (C/W)"}], "functions": [{"expr": "25 + theta*x", "label": "Tj"}, {"expr": "125", "label": "limit", "color": "#dc2626"}]}
```

## Copper pours spread heat

A part soldered to a small pad cooks; the same part with a large **copper pour**
(a filled area of copper) connected to its thermal pad spreads the heat over a big
area that convects to air. More copper area means lower thermal resistance - a
broad, flattening curve:

```plot
{"title": "Thermal resistance vs copper pour area (diminishing returns)", "xLabel": "copper pour area (cm^2)", "yLabel": "theta to air (C/W)", "xRange": [1, 50], "yRange": [0, 90], "grid": true, "functions": [{"expr": "15 + 120/x", "label": "theta_pour"}]}
```

The curve flattens: doubling a small pour helps a lot, doubling a big one barely
moves it - air convection eventually limits you.

## Thermal vias: pull heat to the other side

A power part on top can dump heat through an array of **thermal vias** under its
thermal pad into an internal or bottom plane, which then spreads and convects.
A grid of vias under a QFN's centre pad is standard practice. Each via is a small
parallel thermal path - more vias, less resistance (until diminishing returns).

```mermaid
flowchart TB
  CHIP["power chip (top)"] --> PAD["thermal pad + copper pour"]
  PAD --> VIAS["thermal via array"]
  VIAS --> PLANE["internal/bottom plane"]
  PLANE --> AIR["convects to air"]
```

```matlab
Tamb = 25; P = 2; theta_ja = 35;
Tj = Tamb + P*theta_ja;            % 95 C junction temperature
margin = 125 - Tj;                 % 30 C headroom to a 125 C limit
```

```python
Tamb, P, theta_ja = 25, 2, 35
Tj = Tamb + P*theta_ja             # 95 C
margin = 125 - Tj                  # 30 C headroom
```

> **Practical insight:** read $\theta_{ja}$ from the datasheet but trust it only
> with the **same copper** they tested on (often "1 oz, 4-layer, 2 in^2 pour").
> On a tiny board with little copper, the real $\theta_{ja}$ is far worse - add
> pour and thermal vias.

**Next:** compute impedance and watch a reflection in code.
