# Filtration

Sedimentation removes most solids, but the clarified water still carries
fine particles and floc that escaped settling. **Granular media filtration**
polishes it by passing water down through a bed of **sand** (often over a
supporting gravel layer, or with an anthracite layer on top - a
**dual-media** filter). This is the last particle barrier before
disinfection, and it is critical for removing chlorine-resistant pathogens
like *Cryptosporidium* cysts.

Removal is not just straining. Particles are captured by **depth
filtration** - trapped throughout the bed by contact, adhesion and
sedimentation onto the grains, not merely on the surface. That is why the
media has depth.

The key design parameter is the **filtration rate** (loading rate):

```text
Filtration rate:
  v = Q / A           [m3/(m2.h)]  = m/h
    Q = flow [m3/h]
    A = filter plan area [m2]

Typical rates:
  Slow sand filter:   0.1 to 0.3 m/h
  Rapid sand filter:  5 to 12 m/h  (most common in cities)

Worked example (sizing rapid filters):
  Q = 208 L/s = 748.8 m3/h
  Design rate v = 8 m/h
  Total area A = Q / v = 748.8 / 8 = 93.6 m2
  Use 4 filters -> ~23.4 m2 each (allows one offline for backwash)
```

As a filter runs, captured solids clog the pores and **head loss** rises.
When head loss reaches a limit (or turbidity breaks through), the filter is
cleaned by **backwashing** - reversing flow to fluidize the bed and flush
out the trapped solids. Provide enough filters that the plant keeps meeting
demand while one is being backwashed.

Filtered-water **turbidity** is the headline quality target: WHO and EPA
push treated turbidity below **1 NTU**, and ideally below **0.3 NTU**,
because low turbidity both signals good particle removal and lets
disinfection work efficiently.

```mermaid
graph TD
    CLAR["Clarified water"] --> BED["Down through sand and anthracite"]
    BED --> DEPTH["Depth filtration captures fines"]
    DEPTH --> FILT["Low turbidity filtrate"]
    FILT --> HL{"Head loss high"}
    HL -->|"no"| FILT
    HL -->|"yes"| BW["Backwash reverse flow"]
    BW --> BED
```

Remember: filtration is depth capture, not just straining; size it by
filtration rate, plan for backwash, and aim for turbidity under 1 NTU
before disinfection.
