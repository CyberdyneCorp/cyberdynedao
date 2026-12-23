# Contaminated site investigation

You cannot clean up what you have not characterized. **Site investigation**
is the phased process of finding out what contaminants are present, where,
in what concentrations, and how they are moving - the data that every later
decision rests on. It is typically staged so effort follows evidence:

- **Phase I - preliminary (historical)** - desk study of the site history,
  past land uses, records and a walkover. No sampling; identifies *areas of
  concern* and whether contamination is plausible.
- **Phase II - confirmatory / investigative** - actual drilling, soil and
  groundwater sampling, and lab analysis to confirm presence and identity.
- **Phase III - detailed / delineation** - map the full extent of the plume
  in three dimensions and define the source zone, enough to design cleanup.

Fieldwork tools include **soil borings** and **monitoring wells** (screened
at the target depth), **direct-push** rigs (Geoprobe) for fast profiling,
and increasingly **Membrane Interface Probe (MIP)** and **LIF** sensors that
log contamination continuously with depth. Samples go to the lab for the
target analytes (BTEX, chlorinated solvents, metals, etc.).

Getting representative samples matters as much as the analysis. Good
practice: purge wells before sampling, minimize aeration for volatiles, use
field QA/QC (blanks, duplicates), and preserve samples correctly.

```text
Delineation math - estimating dissolved contaminant mass:
    M = C * V_water = C * (n_e * V_bulk)

    C        = average dissolved concentration (mg/L = g/m^3)
    n_e      = effective porosity
    V_bulk   = contaminated aquifer volume (m^3)

Worked example:
    plume 100 m long x 40 m wide x 5 m thick = 20000 m^3 bulk
    n_e = 0.30  ->  water volume = 0.30 * 20000 = 6000 m^3
    average C = 2 mg/L = 2 g/m^3
    dissolved mass M = 2 * 6000 = 12000 g = 12 kg
This dissolved mass guides how big a treatment system must be - and it is
often small next to the mass still held in the source zone and sorbed to soil.
```

Sampling density is a trade-off: too few points and you miss the plume; too
many and cost explodes. Grids, judgmental placement near sources, and
statistical designs all get used. The deliverable is the input to the next
lesson: a defensible picture of source, extent and concentrations.

```mermaid
graph TD
    P1["Phase I historical desk study"] --> P2["Phase II drilling and sampling"]
    P2 --> LAB["Lab analysis of analytes"]
    LAB --> P3["Phase III delineate the plume"]
    P3 --> MAP["Extent and source defined"]
    MAP --> DESIGN["Feeds remediation design"]
```

Remember: investigate in phases, sample representatively, delineate in three
dimensions, and quantify the mass - characterization is the foundation of
every cleanup decision.
