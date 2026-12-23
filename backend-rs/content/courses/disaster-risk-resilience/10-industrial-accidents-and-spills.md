# Industrial accidents and spills

Industry stores and moves large quantities of hazardous material - fuels,
solvents, acids, pesticides. A **spill** or release turns that into an
environmental disaster: contaminated rivers and soil, toxic air, fish
kills. Releases reach the environment through three main pathways -
**water** (a river carries a slug of pollutant downstream), **soil and
groundwater** (infiltration to aquifers), and **air** (a toxic or
flammable gas cloud).

The first quantitative step is the **source term** - how much is released,
how fast. For a puncture in a tank, an orifice model estimates the leak:

```text
Liquid leak rate through a hole (Torricelli / Bernoulli)
  Q = Cd x A x sqrt(2 x g x h)

  Cd = discharge coefficient (~0.61 sharp orifice)
  A  = hole area (m2)     g = 9.81 m/s2     h = liquid head above hole (m)

  Example: A = 0.001 m2, h = 4 m
  Q = 0.61 x 0.001 x sqrt(2 x 9.81 x 4)
    = 0.61 x 0.001 x 8.86 = 0.0054 m3/s  (about 5.4 L/s)
```

For an airborne toxic release, the **Gaussian plume model** predicts
downwind concentration; for a river spill, an advection-dispersion model
predicts how the peak concentration attenuates as it travels. These tell
responders where the hazard is heading and how long until it arrives.

Prevention and response are layered: **secondary containment** (bunds or
dikes sized to hold the largest tank plus rainfall), **spill kits and
booms**, and formal emergency plans. In Brazil this is governed by
**CONAMA** resolutions and licensing; a facility's **PEI** (individual
emergency plan) is mandatory for oil-handling sites.

```mermaid
graph TD
    RELEASE["Hazardous release"] --> SOURCE["Estimate source term"]
    SOURCE --> WATER["Water pathway"]
    SOURCE --> SOIL["Soil and groundwater pathway"]
    SOURCE --> AIR["Air pathway plume"]
    WATER --> CONTAIN["Booms and containment"]
    AIR --> EVAC["Downwind evacuation"]
    SOIL --> REMED["Remediation"]
```

Remember: response starts with the **source term** - you cannot predict
where a spill goes or protect people downstream until you know how much is
escaping and how fast.
