# Anaerobic reactors (UASB)

**Anaerobic** treatment degrades organic matter **without oxygen**, and
its end product is **biogas** (mostly methane) - energy rather than a cost.
It also produces far **less sludge** than aerobic processes and needs no
aeration, which is why the **UASB (Upflow Anaerobic Sludge Blanket)**
reactor became a standard first stage for warm-climate sewage, especially
in Brazil.

How a UASB works: raw sewage enters at the **bottom** and flows **upward**
through a dense **blanket** of anaerobic sludge granules. The bugs convert
organics to biogas as the water rises. At the top a clever **three-phase
separator (GLS - gas, liquid, solid)** splits the biogas off, lets sludge
settle back down, and releases the clarified liquid.

Trade-offs versus aerobic: anaerobic treatment reaches lower BOD removal
(about 60 to 75 percent), so it is usually **followed by a polishing
step** (a trickling filter, pond, or activated sludge) to meet discharge
limits. But it slashes energy use and sludge output.

The design driver is the **volumetric organic loading rate** and the
**upflow velocity**:

```text
Design example - UASB volume and upflow velocity

Given:
  Q = 3,200 m3/day
  COD load = 1,600 kg COD/day
  Volumetric loading Lv = 3.0 kg COD per m3 per day (typical for sewage)

Reactor volume:
  V = load / Lv = 1,600 / 3.0 = about 533 m3

Hydraulic retention time:
  HRT = V / Q = 533 / 3,200 = 0.167 day = about 4 hours

Check upflow velocity (need <= ~1.0 m/h for sewage).
  If depth H = 4.5 m, plan area A = V / H = 533 / 4.5 = 118 m2
  v_up = Q / A = (3,200 / 24) / 118 = 133.3 / 118 = about 1.13 m/h
  -> slightly high, so increase area (reduce depth or add a reactor).
```

```mermaid
graph TD
    IN["Raw sewage enters at bottom"] --> BLANKET["Upflow through sludge blanket"]
    BLANKET --> GLS["Three phase separator at top"]
    GLS --> GAS["Biogas mostly methane"]
    GLS --> OUT["Clarified effluent to polishing"]
    GLS --> SETTLE["Sludge settles back down"]
    SETTLE --> BLANKET
```

Remember: UASB treats sewage anaerobically with little energy and little
sludge, recovering biogas - but its partial removal usually needs an
aerobic polishing stage to hit final standards.
