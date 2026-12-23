# Environmental toxicology

**Environmental toxicology** studies how chemical, physical and
biological agents cause adverse effects in living organisms and how those
agents behave once released. It provides the biological knowledge that
hazard identification and dose-response assessment depend on.

A few organizing concepts:

- **Toxicokinetics (ADME)** - what the body does to the substance:
  **A**bsorption, **D**istribution, **M**etabolism, **E**xcretion. This
  determines the **internal dose** that actually reaches target tissue.
- **Toxicodynamics** - what the substance does to the body: the mechanism
  of the adverse effect at the target site.
- **Bioaccumulation and biomagnification** - lipophilic, persistent
  substances (methylmercury, PCBs, many organochlorines) build up in
  tissue and concentrate up the food chain, so top predators and humans
  eating them carry the highest burden.
- **Acute versus chronic** - a single high dose versus long-term low-level
  exposure can produce entirely different effects.

The classic principle, from Paracelsus, is *"the dose makes the poison"* -
almost anything is toxic above some level, and many essential elements
(copper, selenium, zinc) are harmful both when deficient and when in
excess.

```mermaid
graph LR
    SRC["Source release"] --> ENV["Environmental fate"]
    ENV --> UPTAKE["Uptake and absorption"]
    UPTAKE --> ADME["Distribution metabolism excretion"]
    ADME --> TARGET["Target tissue internal dose"]
    TARGET --> EFFECT["Adverse effect"]
```

A quantitative anchor: **bioaccumulation** is often summarized by a
**Bioconcentration Factor (BCF)**, the ratio of concentration in an
organism to that in water at steady state.

```text
BCF = C_organism / C_water

Example (a persistent organic pollutant in fish):
  C_organism = 2.5 mg per kg tissue
  C_water    = 0.0005 mg per L
  BCF        = 2.5 / 0.0005 = 5000 L per kg

A BCF of 5000 signals strong bioaccumulation - the fish concentrates the
substance 5000-fold over the surrounding water, so a diet-based exposure
pathway may dominate the human risk even at low water concentrations.
```

Remember: toxicology tells us *how* an agent harms and *how much* reaches
the target. ADME sets the internal dose, bioaccumulation can amplify
exposure, and the dose always makes the poison.
