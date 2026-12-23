# Constructed wetlands

A **constructed wetland** is an engineered ecosystem - a shallow, planted
basin - that treats water (municipal wastewater, stormwater, mine or
agricultural runoff) using the same processes as natural wetlands:
sedimentation, plant uptake, and above all **microbial transformation** in
the root zone. It is a flagship of ecological engineering: pollutants in,
clean water and habitat out, with little energy input.

Two main types:

- **Surface-flow (free water surface)** - water flows over the soil among
  emergent plants; looks like a marsh, good for polishing and habitat.
- **Subsurface-flow** - water moves through a gravel bed planted with
  reeds; more efficient per area for BOD and pathogens, less odor and
  mosquito exposure. Can be horizontal or vertical flow.

Design is driven by the **required removal**. A common first-order
areal model (the k-C* model) sizes the wetland:

```text
First-order areal (k-C*) sizing for a constructed wetland:

    A = (Q / k) * ln( (Ci - C*) / (Ce - C*) )

    A  = wetland surface area (m2)
    Q  = flow rate (m3/day)
    k  = areal rate constant (m/day)     [pollutant and type specific]
    Ci = inlet concentration  (mg/L)
    Ce = target outlet conc.  (mg/L)
    C* = background concentration (mg/L)

Worked example - BOD removal:
    Q = 500 m3/day, k = 0.10 m/day, Ci = 150, Ce = 30, C* = 5 mg/L
    A = (500 / 0.10) * ln((150 - 5)/(30 - 5))
      = 5000 * ln(145/25)
      = 5000 * ln(5.8)
      = 5000 * 1.758 = 8789 m2  (~0.88 ha)
```

So treating 500 m3/day of this wastewater to 30 mg/L BOD needs roughly
**0.9 hectare** of wetland. Halving the target outlet concentration
increases the required area (the log term grows), which is why land area
often limits how clean the effluent can get.

```mermaid
graph LR
    IN["Inflow polluted water"] --> SETTLE["Sedimentation settles solids"]
    SETTLE --> ROOT["Root zone microbial treatment"]
    ROOT --> UPTAKE["Plant nutrient uptake"]
    UPTAKE --> OUT["Cleaner outflow"]
    ROOT --> HAB["Wetland habitat co benefit"]
```

Remember: a constructed wetland is a designed ecosystem sized from the
required pollutant removal (k-C* model) - the microbes in the root zone do
most of the work, and habitat is a bonus.
