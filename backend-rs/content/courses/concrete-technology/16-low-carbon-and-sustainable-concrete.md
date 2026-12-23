# Low-carbon and sustainable concrete

Cement is responsible for roughly **7-8% of global CO2 emissions**, almost all
of it from **clinker**: about 60% of the CO2 is *process* emissions from
calcining limestone (CaCO3 -> CaO + CO2) and the rest is fuel to reach ~1450 C.
Because concrete is used in enormous volumes, small improvements per tonne add
up to a huge climate lever - and lowering carbon usually improves durability too.

The main strategies, roughly in order of impact today:

- **Clinker substitution (SCMs)** - replace part of the clinker with fly ash,
  slag, calcined clay or limestone powder. **LC3** (limestone calcined clay
  cement) can cut clinker to ~50% with comparable performance. This is the
  single biggest near-term lever.
- **Optimize the mix** - use only the cement you need; use superplasticizers to
  lower w/c and cement content; specify strength at **56 or 91 days** where the
  schedule allows, so slower SCM-rich mixes qualify.
- **Better aggregates and recycled content** - recycled concrete aggregate,
  optimized grading to reduce paste demand.
- **CO2 curing / mineralization** - inject CO2 that reacts and is permanently
  stored as carbonate in the concrete.
- **Novel binders** - alkali-activated (geopolymer) and calcined-clay systems
  that avoid or reduce Portland clinker.

A **carbon footprint** is quantified per unit of concrete and, better, per unit
of delivered strength:

```text
Embodied carbon of a mix (cradle-to-gate):
    GWP = sum( mass_i * EF_i )       kg CO2e per m3
      EF = emission factor of each material

Example (per m3):
    CEM I 320 kg x 0.90 kgCO2e/kg = 288
    Fly ash 80 kg x 0.01          =   0.8
    Aggregates 1850 kg x 0.005    =   9.3
    Water + admixture             ~   3
    Total ~ 301 kgCO2e/m3
Replacing 30% of CEM I with fly ash cuts ~86 kgCO2e/m3 (~28%).
Report per MPa: GWP / f_ck, to reward strength-efficient mixes.
```

```mermaid
graph TD
    CLK["Clinker is the CO2 hotspot"] --> SUB["Substitute clinker with SCMs and LC3"]
    CLK --> OPT["Optimize mix lower cement"]
    SUB --> LOW["Lower embodied carbon"]
    OPT --> LOW
    ALT["Novel binders geopolymer"] --> LOW
    CO2C["CO2 curing mineralization"] --> LOW
    LOW --> METRIC["Report kg CO2e per m3 and per MPa"]
```

Remember: clinker is the carbon problem, so the biggest lever is replacing it
with SCMs (LC3, fly ash, slag) while optimizing the mix - and you judge progress
by embodied carbon per cubic meter and, better, per MPa of delivered strength.
