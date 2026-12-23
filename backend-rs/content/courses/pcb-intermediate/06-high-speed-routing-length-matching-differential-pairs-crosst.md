# High-speed routing: length matching, differential pairs & crosstalk

Modern buses (DDR memory, USB, HDMI, PCIe, Ethernet) push edges into the
hundreds of picoseconds. Routing them is about **timing** and **coupling**.

## Length matching: aligning arrivals

In a parallel bus, all bits must arrive **at the same time**. Since signals travel
at ~6 ps/mm, a length difference becomes a **skew** in time:

$$t_{skew} = \frac{\Delta\ell}{v}, \qquad v \approx 1.5\times10^8\ \text{m/s}.$$

So a 10 mm mismatch is ~67 ps of skew - enough to break a fast DDR bus. The fix is
**serpentine routing**: deliberately wiggling the short traces to add length until
all match. Slide the mismatch and watch the skew grow:

```plot
{"title": "Timing skew from a length mismatch (slide propagation speed)", "xLabel": "length mismatch (mm)", "yLabel": "skew (ps)", "xRange": [0, 30], "yRange": [0, 220], "grid": true, "controls": [{"name": "v", "range": [120, 200], "value": 150, "label": "speed (mm/ns)"}], "functions": [{"expr": "1000*x/v", "label": "skew (ps)"}]}
```

## Differential pairs: two wires, one signal

Fast interfaces carry a signal as the **difference** of two traces driven
oppositely (+ and -). Benefits:

- **Noise rejection** - noise hits both equally and cancels in the difference.
- **Low emission** - the two opposite currents' fields cancel.
- **Defined impedance** - a controlled **differential impedance** (often 90 or
  100 ohm).

Route diff pairs **tightly coupled, equal length, symmetric**, and keep their
intra-pair skew tiny (length-match *within* the pair as well as between pairs).

```mermaid
flowchart LR
  DRV["differential driver"] -->|"P (+)"| RCV["receiver"]
  DRV -->|"N (-)"| RCV
```

## Vias: not free at high speed

Each via adds a short impedance discontinuity and a **stub** (the unused barrel
past the layer you exit on). On multi-GHz links you **back-drill** stubs away and
minimise via count. Every via on a fast net is a small reflection.

## Crosstalk basics

A switching trace couples into its neighbour through mutual capacitance and
inductance - **crosstalk**. It grows with **coupled length** and shrinks fast with
**spacing**. The common rule is **3W**: keep centre-to-centre spacing at least
three times the trace width. Crosstalk falls steeply with separation:

```plot
{"title": "Relative crosstalk vs trace spacing (slide coupled length)", "xLabel": "edge-to-edge spacing / trace width", "yLabel": "relative crosstalk", "xRange": [0.5, 5], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "Lc", "range": [5, 40], "value": 20, "label": "coupled length (mm)"}], "functions": [{"expr": "(Lc/20)/(1 + (2*x)^2)", "label": "relative crosstalk"}]}
```

```matlab
v = 1.5e8;                         % signal speed on FR4 (m/s)
dl = 10e-3;                        % 10 mm length mismatch
skew = dl/v;                       % ~67 ps
```

```python
v = 1.5e8                          # m/s on FR4
dl = 10e-3                         # 10 mm mismatch
skew = dl/v                        # ~67 ps
```

> **Practical insight:** budget your timing in **picoseconds** and your spacing in
> **trace widths**. Match lengths to the tightest interface's tolerance, keep
> aggressor and victim apart, and minimise vias on the fastest nets.

**Next:** keeping the board cool - thermal design.
