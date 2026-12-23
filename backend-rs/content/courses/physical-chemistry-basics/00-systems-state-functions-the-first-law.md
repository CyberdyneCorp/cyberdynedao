
# Systems, state functions & the first law

Physical chemistry begins by drawing a boundary. Everything inside is the
**system**; everything outside is the **surroundings**. Energy crosses the
boundary in two ways: as **heat** $q$ (driven by a temperature difference) and
as **work** $w$ (e.g. a gas pushing a piston). The **first law of
thermodynamics** is just conservation of energy applied to that boundary:

$$\Delta U = q + w,$$

where $U$ is the **internal energy** — the total kinetic and potential energy of
all the molecules. $U$ is a **state function**: it depends only on the current
state (temperature, pressure, composition), not the path taken to reach it. Heat
and work are *path* quantities — different routes between the same two states can
exchange different $q$ and $w$, but their sum $\Delta U$ is fixed.

For an ideal gas, $U$ depends only on temperature, so internal energy rises
linearly with $T$ (slope set by the heat capacity):

```plot
{"title": "Internal energy of an ideal gas vs temperature", "xLabel": "temperature T (relative)", "yLabel": "internal energy U (relative)", "xRange": [0, 10], "yRange": [0, 15], "grid": true, "functions": [{"expr": "1.5*x", "label": "U = (3/2) n R T (monatomic)", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  SUR["Surroundings"] -->|"heat q"| SYS["System (internal energy U)"]
  SUR -->|"work w"| SYS
  SYS -->|"ΔU = q + w"| STATE["New state"]
```

**Next:** counting energy that goes into volume work — enthalpy.
