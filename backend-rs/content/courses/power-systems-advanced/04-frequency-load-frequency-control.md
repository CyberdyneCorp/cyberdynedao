# Frequency & load-frequency control

Grid **frequency** (50 or 60 Hz) is the heartbeat shared by every connected
machine. It is a direct readout of the **power balance**:

- Generation **exceeds** load -> machines speed up -> frequency **rises**.
- Load **exceeds** generation -> machines slow down -> frequency **falls**.

Because the whole synchronous grid shares one frequency, it is the perfect global
signal for balancing supply and demand second-by-second.

## Governor droop - the fast, automatic response

Each generator's **governor** adjusts mechanical power in response to frequency,
with a deliberate **droop**: a falling frequency commands more power along a
straight line. Droop $R$ is the percent frequency change for 100% power change:

$$\Delta P = -\frac{1}{R}\,\Delta f.$$

Droop lets many generators **share** a load change in proportion to their size
without fighting each other. Slide the droop and watch the line tilt:

```plot
{"title": "Governor droop: power vs frequency deviation (slide droop R)", "xLabel": "frequency deviation (percent)", "yLabel": "generator output (pu)", "xRange": [-2, 2], "yRange": [0, 2], "grid": true, "controls": [{"name": "R", "range": [2, 8], "value": 5, "label": "droop R (percent)"}], "functions": [{"expr": "1 - x/R", "label": "P = P0 - (1/R) df"}]}
```

A 5% droop means a 5% frequency drop would call for 100% more output. Smaller
droop = stiffer response.

## The two control layers

| Layer | Speed | Job |
|-------|-------|-----|
| Primary (governor droop) | seconds | arrest the frequency drop, share load |
| Secondary (**AGC**) | minutes | restore frequency to exactly 50/60 Hz, return interchange to schedule |

**AGC** (automatic generation control) sends signals to chosen generators every
few seconds to nudge the frequency back to nominal and keep each region exporting
its scheduled power (via the **area control error**).

```mermaid
flowchart LR
  LOAD["load change"] --> FREQ["frequency deviates"]
  FREQ --> GOV["governors (droop): fast, partial"]
  GOV --> AGC["AGC: slow, restores 50/60 Hz"]
  AGC --> GEN["generation setpoints"]
  GEN --> FREQ
```

## Real-world example

When a 1 GW generator trips, frequency dips within seconds; governors across the
grid pick up the slack (arresting the dip), then AGC ramps reserves to restore
nominal frequency over minutes. Operators hold **spinning reserve** for exactly
this. Grids enforce frequency tightly (e.g. 49.8-50.2 Hz); breach the limits and
**under-frequency load shedding** sheds load automatically to save the system.

```matlab
R = 0.05; df = -0.01;              % 5% droop, 1% (0.5 Hz) frequency dip
dP = -(1/R)*df;                    % each unit picks up 0.2 pu more
```

```python
R = 0.05; df = -0.01               # 5% droop, 1% frequency dip
dP = -(1/R)*df                     # each unit picks up 0.2 pu more
```

**Next:** the renewables reshaping all of this.
