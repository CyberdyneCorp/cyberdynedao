# Distance (impedance) protection & zones

On transmission lines, overcurrent grading becomes impractical — fault levels vary
with system conditions. **Distance protection** instead measures the **impedance**
from the relay to the fault: $Z = V/I$ at the relay. Because line impedance is
roughly proportional to **length**, impedance is a proxy for *distance to fault*,
and it barely depends on the source strength.

The relay trips if the measured $Z$ falls **inside** a region of the
resistance–reactance (R–X) plane (a *mho* or *quadrilateral* characteristic).
Protection is staged in **zones** of increasing reach and delay:

- **Zone 1** — ~**80–90%** of the line, **instantaneous**. Stops short of the
  remote bus so it never overreaches into the next line.
- **Zone 2** — ~**120–150%** (whole line + into the next), **delayed** (~0.3–0.5 s);
  backup for the far end.
- **Zone 3** — reaches into the adjacent line(s), longer delay; remote backup.

```mermaid
flowchart LR
  R["distance relay"] --- BUS1["local bus"]
  BUS1 --- L1["protected line"]
  L1 --- BUS2["remote bus"]
  BUS2 --- L2["next line"]
  R -. "Zone 1: 80% — instant" .-> L1
  R -. "Zone 2: 120% — delayed" .-> BUS2
  R -. "Zone 3: into next line — backup" .-> L2
```

The stepped reach-vs-time picture is the heart of distance protection — closer
faults clear instantly, faults beyond the protected line are backed up after a
delay:

```plot
{"title": "Distance protection: trip time vs fault location (stepped zones)", "xLabel": "fault distance (% of protected line)", "yLabel": "trip time (s)", "xRange": [0, 200], "yRange": [0, 1.4], "functions": [{"expr": "0.02 + 0*x", "label": "Zone 1 reach (to 80%)", "color": "#2563eb"}, {"expr": "0.4 + 0*x", "label": "Zone 2 delay", "color": "#16a34a"}, {"expr": "1.0 + 0*x", "label": "Zone 3 delay", "color": "#dc2626"}], "points": [{"x": 80, "y": 0.02, "label": "Zone 1 ends at ~80%", "color": "#2563eb", "size": 6}, {"x": 150, "y": 0.4, "label": "Zone 2 ends at ~150%", "color": "#16a34a", "size": 6}]}
```

Distance relays must cope with **fault resistance**, **load encroachment** (heavy
load looks like a low impedance) and **power swings**, all handled by the shape of
the characteristic and supervisory logic.

**Next:** making the far end clear instantly too — pilot schemes.
