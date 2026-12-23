# Bioremediation and phytoremediation

Instead of pumping contaminants out, **bioremediation** and
**phytoremediation** let biology destroy or immobilize them, often **in
situ** (in place) and at lower cost.

**Bioremediation** harnesses microorganisms that use contaminants as food or
electron acceptors, degrading them - ideally to harmless end products like
CO2, water and chloride. Two strategies:

- **Biostimulation** - the right microbes are already present; you add what
  is limiting (oxygen, nutrients, an electron donor) to speed them up.
- **Bioaugmentation** - the needed microbes are absent, so you inject a
  cultured strain (e.g. *Dehalococcoides* for chlorinated-solvent
  dechlorination).

The redox condition decides the pathway. **Aerobic** bacteria readily
oxidize petroleum hydrocarbons (BTEX) when oxygen is supplied. Chlorinated
solvents like PCE and TCE instead need **anaerobic reductive dechlorination**,
where an added electron donor (lactate, emulsified vegetable oil) drives
stepwise removal of chlorine atoms: PCE to TCE to DCE to vinyl chloride to
ethene. Watch for **vinyl chloride** - a more toxic intermediate that means
the process must be allowed to run to completion.

```text
Aerobic biodegradation of benzene (stoichiometry):
    C6H6 + 7.5 O2  ->  6 CO2 + 3 H2O

    Oxygen demand:  7.5 mol O2 per mol benzene
    = 7.5 * 32 g/mol O2  per  78 g/mol benzene
    = 240 / 78 = 3.08 g O2 per g benzene degraded

First-order in-situ decay (attenuation):
    C(t) = C0 * exp(-k * t)
    half-life  t_half = ln(2) / k
    e.g. k = 0.002 /day  ->  t_half = 0.693 / 0.002 = 347 days
This oxygen demand tells you how much air or oxygen release compound to add.
```

**Phytoremediation** uses **plants** to clean soil and shallow groundwater
through several mechanisms:

- **Phytoextraction** - plants (hyperaccumulators) take up metals into
  harvestable tissue.
- **Rhizodegradation** - root-zone microbes break down organics, stimulated
  by root exudates.
- **Phytostabilization** - roots immobilize contaminants, limiting spread.
- **Phytovolatilization / hydraulic control** - deep-rooted trees (poplars,
  willows) transpire large volumes, drawing down and containing plumes.

It is low-cost and green but slow, limited to the root depth, and the
harvested biomass may itself need disposal.

```mermaid
graph TD
    ORG["Organic contaminant"] --> AER["Aerobic add oxygen and nutrients"]
    AER --> CO2["CO2 water and chloride"]
    CHL["Chlorinated solvent"] --> ANA["Anaerobic reductive dechlorination"]
    ANA --> ETH["Stepwise to ethene"]
    METAL["Metals in soil"] --> PHYTO["Phytoextraction by plants"]
    PHYTO --> HARV["Harvest biomass"]
```

Remember: bioremediation lets microbes destroy organics (aerobic for
petroleum, anaerobic for chlorinated), and phytoremediation uses plants to
extract, degrade, stabilize or hydraulically contain - biology as the cleanup engine.
