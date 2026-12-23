# Geotechnical investigation and SPT

You cannot design a foundation for ground you have not characterized. A
**geotechnical investigation** determines the soil profile, groundwater
level, and strength and stiffness of each layer, so the designer knows
what is under the structure before choosing a foundation type.

The workhorse in most of the world is the **Standard Penetration Test
(SPT)**, standardized in Brazil as **ABNT NBR 6484** and internationally
as ASTM D1586. A sampler is driven into the borehole base by a 65 kg
hammer falling 75 cm; the number of blows to drive the final 30 cm is the
**N value** (in Brazil, N-SPT or `N60` after energy correction). High N
means dense sand or stiff clay; low N means loose or soft ground.

The N value feeds correlations for strength and stiffness. A common
first-pass estimate of an **allowable bearing pressure** for shallow
footings on sand uses N directly. One classic rule of thumb:

```text
Allowable bearing pressure (footing on sand), Terzaghi-Peck style:

    q_all ~= 10 * N60      [kPa], for settlement limited to ~25 mm

Worked example - medium-dense sand, N60 = 20:

    q_all ~= 10 * 20 = 200 kPa

So a 2.0 m x 2.0 m footing could carry about:

    Q_all = q_all * A = 200 kPa * (2.0 * 2.0) m^2 = 800 kN
```

The full investigation combines **borings** (SPT, sampling), sometimes
**CPT** (cone penetration) for a continuous profile, and lab tests on
recovered samples for classification (USCS / ABNT NBR 6502), Atterberg
limits, and consolidation. Groundwater is logged because it changes
effective stress and therefore strength.

```mermaid
graph TD
    SITE["Site and loads"] --> BORE["Borings and SPT"]
    BORE --> N["N values per layer"]
    BORE --> GW["Groundwater level"]
    BORE --> LAB["Lab tests classify and strength"]
    N --> PROFILE["Soil profile and parameters"]
    GW --> PROFILE
    LAB --> PROFILE
    PROFILE --> DESIGN["Foundation design decisions"]
```

Remember: the investigation is not paperwork - every strength, stiffness,
and water table used later comes from it. Under-investigating is the most
expensive economy in foundation engineering.
