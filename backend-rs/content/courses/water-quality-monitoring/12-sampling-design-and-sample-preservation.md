# Sampling design and sample preservation

A perfect laboratory cannot rescue a bad sample. The number is only as
good as the water that reached the lab, so **sampling design** and
**preservation** are where quality is won or lost.

**Design** answers where, when, and how often:

- **Representativeness** - the sample must reflect the water body, not a
  puddle by the bank. Sample in the mixed flow, at the right depth.
- **Grab vs composite** - a **grab** sample captures one instant (good for
  DO, pH, coliforms that change fast); a **composite** blends many aliquots
  over time or space for an average load (good for effluent loading).
- **Sampling frequency** - enough points in time to capture variation
  (storm events, seasonal cycles, diurnal DO swings), not just fair-weather
  days.
- **Chain of custody** - documented handling from field to lab so results
  are legally defensible.

**Preservation** stops the sample changing between field and bench.
Different parameters need different treatment - **Standard Methods** and
**ABNT NBR** tabulate them:

| Parameter        | Container   | Preservation          | Max holding time |
| ---------------- | ----------- | --------------------- | ---------------- |
| Dissolved oxygen | glass BOD   | fix on site or probe  | analyze at once  |
| BOD5             | plastic     | cool to 4 C           | 48 hours         |
| Metals           | plastic     | HNO3 to pH below 2    | 6 months         |
| Nutrients        | plastic     | cool 4 C or H2SO4     | 28 days          |
| Coliforms        | sterile     | cool 4 C, dark        | 24 hours         |

Some parameters must be measured **in the field** because they change
almost instantly - DO, pH, temperature, free chlorine, and turbidity are
best read on site with a calibrated probe.

The load a sample represents combines concentration with flow:

```text
Pollutant load:

Load (kg/day) = Concentration (mg/L) * Flow (m3/day) / 1000

Worked example:
  BOD concentration = 40 mg/L
  effluent flow     = 2000 m3/day
  Load = 40 * 2000 / 1000 = 80 kg BOD/day
```

```mermaid
graph LR
    PLAN["Design where when how often"] --> COLLECT["Collect grab or composite"]
    COLLECT --> FIELD["Measure DO pH temperature on site"]
    COLLECT --> PRESERVE["Preserve cool acidify"]
    PRESERVE --> CUSTODY["Chain of custody"]
    CUSTODY --> LAB["Analyze within holding time"]
```

Remember: representative design, the right grab-or-composite choice,
field measurement of the volatile parameters, correct preservation, and
holding times - miss any and the lab result describes a sample that no
longer exists.
