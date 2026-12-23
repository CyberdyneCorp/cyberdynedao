# The chemical process industries

Chemical engineers work across a broad set of **process industries** -
sectors that transform matter through physical and chemical steps. They
share the same fundamentals but differ enormously in scale, product value
and the rules they operate under.

The major sectors:

- **Petrochemical and refining** - crude oil and natural gas become
  fuels, and the building-block chemicals (ethylene, propylene, benzene)
  that feed everything downstream. Huge scale, continuous operation, thin
  margins per kilogram. Governed by codes like **ASME BPVC** for pressure
  equipment and **API** standards.
- **Pharmaceutical and fine chemicals** - high-value, low-volume products
  made in batches. Purity and traceability are everything, under **GMP**
  (Good Manufacturing Practice) and **ICH** quality guidelines. A gram can
  be worth more than a tonne of fuel.
- **Food and beverage** - drying, evaporation, pasteurization,
  fermentation and separation, under food-safety rules such as **HACCP**.
  Gentle conditions to preserve quality.
- **Materials, polymers and specialty** - plastics, coatings, fertilizers,
  semiconductors and battery materials. Product **performance** (strength,
  purity, particle size) defines the spec.

A useful way to compare them is **volume versus value**:

```text
Sector            Volume        Value per kg   Mode        Key regime
Petrochemical     very high     low            continuous  ASME/API
Bulk materials    high          low-medium     continuous  performance
Food              medium        medium         both        HACCP
Pharma / fine     low           very high      batch       GMP/ICH
```

```mermaid
graph TD
    CPI["Chemical process industries"] --> PET["Petrochemical and refining"]
    CPI --> PHARMA["Pharma and fine chemicals"]
    CPI --> FOOD["Food and beverage"]
    CPI --> MAT["Materials and polymers"]
    PET --> CONT["High volume continuous"]
    PHARMA --> BATCH["High value batch"]
    FOOD --> QUALITY["Gentle quality driven"]
    MAT --> SPEC["Performance spec driven"]
```

Remember: the same unit operations appear everywhere, but scale, value
and regulation shape how each industry uses them - continuous and cheap at
one end, batch and precious at the other.
