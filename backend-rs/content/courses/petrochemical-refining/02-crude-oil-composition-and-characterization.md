# Crude oil composition and characterization

Crude oil is a complex mixture of **hydrocarbons** plus small amounts of
sulfur, nitrogen, oxygen and metals. The hydrocarbons fall into families:
**paraffins** (straight and branched alkanes), **naphthenes**
(cycloalkanes), **aromatics** (benzene rings) and **asphaltenes** (heavy
polar molecules). The **PONA** analysis reports paraffins, olefins,
naphthenes and aromatics; crude has essentially no olefins, so it is
mostly a PNA mix.

Two numbers dominate how a crude is valued:

- **API gravity** - a density scale. Higher API means lighter (more
  valuable light ends). Light crude is above 31.1 API, heavy below 22.3.
- **Sulfur content** - crude below about 0.5 weight percent sulfur is
  **sweet**; above is **sour**. Sour crude needs more hydroprocessing, so
  it trades at a discount.

API gravity is defined from specific gravity at 60 degrees Fahrenheit:

```text
API gravity = (141.5 / SG_60/60) - 131.5

Example: a crude with specific gravity 0.85
  API = 141.5 / 0.85 - 131.5
      = 166.47 - 131.5
      = 34.97 API   -> a light, desirable crude
```

The single most important characterization tool is the **True Boiling
Point (TBP) curve** (ASTM D2892): a batch distillation that shows the
cumulative volume that boils below each temperature. It tells the refiner
how much of each product cut the crude can yield before any conversion.

```mermaid
graph TD
    CRUDE["Crude oil sample"] --> ASSAY["Crude assay"]
    ASSAY --> API["API gravity and density"]
    ASSAY --> SULF["Sulfur sweet or sour"]
    ASSAY --> TBP["True boiling point curve"]
    ASSAY --> PONA["PONA hydrocarbon families"]
    TBP --> CUTS["Predicted product cut yields"]
```

Remember: the assay - API gravity, sulfur, TBP curve and PONA - is the
refiner's spec sheet for the feedstock. It decides which crudes to buy
and how to run them.
