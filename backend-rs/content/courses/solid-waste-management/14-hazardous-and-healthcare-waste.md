# Hazardous and healthcare waste

Some streams are too dangerous for the ordinary MSW system and need
dedicated handling. Two families dominate: **industrial hazardous waste**
and **healthcare (medical) waste**.

**Hazardous waste** is the **Class I** of ABNT NBR 10004 - waste that is
flammable, corrosive, reactive, toxic or pathogenic. It must be segregated
at source, labelled, and tracked with a **manifest** (documentation
following the waste from generator to final destination) so it can never be
"lost" into the environment. International movement is governed by the
**Basel Convention**. Treatment routes include:

- **Incineration** at high temperature for organic toxics (destroys the
  hazard; requires strict air-pollution control).
- **Physico-chemical treatment** (neutralisation, precipitation) for
  corrosives and metal-bearing liquids.
- **Stabilisation and solidification**, then disposal in a dedicated
  **Class I secure landfill** with a double liner.

**Healthcare waste** (residuos de servicos de saude, RSS) is regulated in
Brazil by **CONAMA 358** and **ANVISA RDC 222**, which sort it into groups:

- **Group A - infectious/biological** (cultures, contaminated materials) -
  treated to sterilise, typically by **autoclaving** (steam) before
  disposal.
- **Group B - chemical** (drugs, reagents) - treated like hazardous waste.
- **Group C - radioactive** - held for decay under nuclear rules.
- **Group D - common** (non-contaminated) - ordinary MSW route.
- **Group E - sharps** (needles, blades) - rigid puncture-proof containers.

Segregation at the point of generation is the golden rule: mixing a small
infectious fraction into general waste contaminates the whole load.

```python
# Why segregation matters: a little contamination spoils a lot
general_waste = 950        # kg of common (Group D) waste
infectious = 50            # kg of Group A mixed in by mistake

# Once mixed, the ENTIRE load must be treated as infectious
contaminated_total = general_waste + infectious
print(f"Load needing infectious treatment: {contaminated_total} kg")  # 1000 kg
# 50 kg of hazard forced 1000 kg through costly treatment - a 20x penalty
penalty = contaminated_total / infectious
print(f"Mass penalty from poor segregation: {penalty:.0f}x")          # 20x
```

```mermaid
graph TD
    SOURCE["Generation point"] --> SEG{"Segregate by group"}
    SEG -->|"Group A infectious"| AUTO["Autoclave sterilise"]
    SEG -->|"Group B chemical"| HAZ["Hazardous treatment"]
    SEG -->|"Group E sharps"| RIGID["Rigid sealed container"]
    SEG -->|"Group D common"| MSW["Ordinary MSW route"]
    AUTO --> DISPOSE["Safe final disposal"]
    HAZ --> DISPOSE
    RIGID --> DISPOSE
```

Remember: hazardous and healthcare waste are managed by **segregate,
track, treat, secure**. The cheapest and safest control is separating the
dangerous fraction at the source, before it can contaminate everything it
touches.
