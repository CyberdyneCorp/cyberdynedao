# Second life, recycling & alternatives

A Li-ion pack that drops to ~$80\%$ SoH is "done" for an EV but still holds most
of its energy. Sustainability and supply demand we look past first use.

## Second life

An $80\%$-SoH EV pack is fine for a **less demanding** job - stationary storage,
backup power, solar buffering - where weight and peak power matter less. After a
diagnostic grading, retired EV modules get rebuilt into BESS, getting a second
5-10 years before recycling. The catch: mixed history means uneven aging, so
second-life packs need careful BMS screening and balancing.

```mermaid
flowchart LR
  EV["EV use (100 -> 80% SoH)"] --> GRADE["grade & test"]
  GRADE --> SECOND["second life: stationary storage (80 -> 60%)"]
  SECOND --> RECYCLE["recycle: recover Li, Ni, Co, Cu"]
  RECYCLE --> NEW["new cells"]
```

## Recycling

At true end of life, recycling recovers the valuable metals - **lithium,
nickel, cobalt, copper** - by **pyrometallurgy** (smelting), **hydrometallurgy**
(leaching), or **direct recycling** (recovering cathode material intact). It
closes the loop on a constrained, geopolitically sensitive supply chain and cuts
the mining footprint.

## Alternatives and complements

No single technology wins everywhere - match the device to the job:

| Technology | Energy density | Strength | Best for |
|------------|----------------|----------|----------|
| **Supercapacitor** | very low | huge power, ~1M cycles, fast | power buffering, regen bursts |
| **Solid-state Li** | very high (potential) | safer, denser (maturing) | next-gen EV (emerging) |
| **Flow battery** | low (per volume) | decouples power and energy, very long life | long-duration grid storage |
| **Sodium-ion** | medium | cheap, no lithium/cobalt | cost-driven storage |

A **supercapacitor** stores charge physically (no slow chemistry), so it charges
and discharges in **seconds** and survives a million cycles - but holds little
energy. It pairs beautifully with a battery: the cap handles the fast bursts
(regenerative braking, pulse loads) while the battery handles the bulk energy.
The Ragone tradeoff again - power vs energy:

```plot
{"title": "Supercapacitor vs battery on the power-energy map (slide device)", "xLabel": "specific power (W/kg)", "yLabel": "specific energy (Wh/kg)", "xRange": [50, 12000], "yRange": [0, 260], "grid": true, "controls": [{"name": "shift", "range": [0.5, 2], "value": 1, "label": "tech improvement factor"}], "functions": [{"expr": "shift*220/(1 + x/250)", "label": "battery (high energy)", "color": "#2563eb"}, {"expr": "shift*8*(1 + x/2000)", "label": "supercapacitor (high power)", "color": "#16a34a"}]}
```

**Flow batteries** pump liquid electrolyte from tanks through a cell stack, so you
size **power** (stack) and **energy** (tank volume) **independently** - ideal for
multi-hour grid storage. Scaling energy is just bigger tanks:

```plot
{"title": "Flow battery: energy scales with tank volume, power fixed (slide concentration)", "xLabel": "tank volume (m3)", "yLabel": "stored energy (MWh)", "xRange": [0, 50], "yRange": [0, 30], "grid": true, "controls": [{"name": "conc", "range": [0.3, 0.8], "value": 0.5, "label": "electrolyte energy density (MWh/m3)"}], "functions": [{"expr": "conc*x", "label": "energy = density * volume"}]}
```

```matlab
soh_retire = 0.80; soh_second_end = 0.60;
usable_second_life = soh_retire - soh_second_end;   % 20% more usable life
```

```python
soh_retire, soh_second_end = 0.80, 0.60
usable_second_life = soh_retire - soh_second_end    # 20% more usable life
```

> **Practical insight:** the future is plural - solid-state for energy-dense EVs,
> flow and sodium-ion for cheap long-duration grid storage, supercapacitors for
> power bursts, and aggressive recycling underneath it all. The BMS skills
> transfer across every one.

**Next:** simulate a model-based estimator (EKF) and the thermal model.
