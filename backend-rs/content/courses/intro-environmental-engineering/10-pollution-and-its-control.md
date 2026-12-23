# Pollution and its control (an overview)

**Pollution** is the introduction of substances or energy into the
environment at rates that cause harm. Two useful distinctions frame every
control decision.

**Point vs non-point sources.** A **point source** discharges from an
identifiable spot - a pipe, a stack, an outfall - and is relatively easy to
permit and treat. A **non-point (diffuse) source** - farm runoff, urban
stormwater, road dust - enters over a wide area and is far harder to
capture. Much modern effort targets diffuse pollution precisely because the
point sources were tackled first.

**The control hierarchy.** The cheapest and most effective control is not
to create the pollutant. In order of preference:

1. **Prevention / source reduction** - change the process so less waste
   forms (cleaner production).
2. **Minimisation and reuse** - recover and recycle within the process.
3. **Treatment** - remove or neutralise what remains (end-of-pipe).
4. **Safe disposal** - contain the unavoidable residual responsibly.

"End-of-pipe" treatment is the last resort, not the default. This mirrors
the waste hierarchy and the shift from "clean up" to "prevent."

```mermaid
graph TD
    POL["Pollution control"] --> PREV["Prevent at source"]
    PREV --> MIN["Minimise and reuse"]
    MIN --> TREAT["Treat end of pipe"]
    TREAT --> DISP["Safe disposal of residual"]
    POL --> SRC{"Point or non-point"}
    SRC -->|"point"| PIPE["Permit and treat outfall"]
    SRC -->|"non-point"| DIFF["Manage runoff over area"]
```

Treatment itself works by moving or destroying the pollutant, using
**physical** (screening, sedimentation, filtration), **chemical**
(coagulation, oxidation, neutralisation) and **biological** (microbes
digesting organics) processes - usually in combination.

A simple **mass balance** underlies most treatment sizing. For a substance
at steady state with no reaction:

```text
Mass in = Mass out
  Q_in x C_in = Q_out x C_out
  If a process removes 80 percent of a 500 mg/L stream:
    C_out = 500 x (1 - 0.80) = 100 mg/L
Loads (mass/time) matter more than concentration alone:
  Load = Q x C   ( e.g. m3/day x g/m3 = g/day )
```

Remember: prevent before you treat, treat before you dispose, and know
whether you are fighting a pipe you can point to or diffuse pollution
spread across the landscape.
