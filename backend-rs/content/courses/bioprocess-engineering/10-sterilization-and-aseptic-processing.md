# Sterilization and aseptic processing

A fermentation must contain **only your organism**. A single contaminant
that grows faster, or makes a toxin, ruins the batch - and in pharma can
be dangerous. So the medium, the vessel, the air and every addition must
be **sterile**, and the process must stay **aseptic** (contamination-free)
throughout the run.

**Heat sterilization** of liquid medium follows first-order **thermal
death kinetics** of spores:

```text
Thermal death of spores (first order):

  dN/dt = -k_d * N        ->      N = N0 * exp(-k_d * t)

  k_d follows Arrhenius:  k_d = A * exp(-Ea / (R * T))

Sterilization criterion - the Del factor:

  Del = ln(N0 / N) = integral of k_d dt over the cycle

A common target reduces viable spores from N0 to a probability
of survival of 1e-3 in the whole batch.
```

Because `k_d` climbs steeply with temperature (high `Ea`) while nutrient
destruction climbs more slowly, **higher temperature for shorter time**
(HTST) kills spores while sparing the medium - the basis of **continuous**
sterilization for large volumes. Small batches use in-situ steam
sterilization of the whole vessel (typically 121 C).

Other streams need their own methods:

- **Inlet and outlet air** - sterilized by **depth or membrane filtration**
  (0.2 micron), not heat.
- **Heat-labile media** (some sugars, vitamins, proteins) - **filter
  sterilized** through 0.2 micron membranes.
- **The running process** - kept aseptic by positive pressure, steam-locked
  valves, sterile sampling, and sterile feed and antifoam additions.

```mermaid
graph TD
    MEDIA["Liquid medium"] --> HEAT["Heat sterilize HTST"]
    AIR["Inlet air"] --> FILT["0.2 micron filter"]
    LABILE["Heat labile additives"] --> MEMB["Membrane filter"]
    HEAT --> REACTOR["Sterile bioreactor"]
    FILT --> REACTOR
    MEMB --> REACTOR
    REACTOR --> ASEPTIC["Aseptic operation"]
```

Worked idea: to raise `Del` you can either hold longer at the same
temperature or, far more efficiently, raise the temperature - because
`k_d` depends exponentially on `T` through the Arrhenius term.

Remember: sterilize medium with heat (HTST spares nutrients), sterilize
air and heat-labile streams by filtration, and hold the whole process
aseptic for the entire run.
