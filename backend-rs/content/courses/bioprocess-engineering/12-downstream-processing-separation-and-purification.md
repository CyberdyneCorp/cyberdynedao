# Downstream processing (separation and purification)

When fermentation ends you have a dilute, complex **broth**: the target
product mixed with cells, unused medium, and many other molecules.
**Downstream processing (DSP)** recovers and purifies it. DSP often
dominates the cost of a product - especially for a high-purity
therapeutic protein - so it is engineered as carefully as the
fermentation.

A typical DSP train has four stages:

1. **Removal of insolubles** - separate cells from liquid by
   **centrifugation** or **microfiltration**. If the product is *inside*
   the cells (intracellular), first **lyse** them (homogenizer, bead mill)
   to release it, then clarify.
2. **Isolation / concentration** - crude concentration and buffer
   exchange: **ultrafiltration**, **precipitation** (e.g. ammonium
   sulfate), or **extraction**.
3. **Purification** - high-resolution separation, usually
   **chromatography** exploiting a molecular property: **ion-exchange**
   (charge), **hydrophobic-interaction**, **size-exclusion**, and highly
   specific **affinity** (e.g. Protein A for antibodies).
4. **Polishing / formulation** - a final chromatography step, then
   **sterile filtration**, concentration and formulation into the final
   dosage form; often **lyophilization** (freeze-drying) for storage.

A quick way to reason about overall recovery is that step yields
**multiply**:

```text
Overall yield = product of the step yields.

Example: four steps at 90 percent each
  Y = 0.90 * 0.90 * 0.90 * 0.90 = 0.656  (about 66 percent)

Lesson: every extra step costs yield, so use as few, high-yield steps as
possible. Ten steps at 90 percent each keep only 0.9^10 = 35 percent.
```

```mermaid
graph LR
    BROTH["Harvest broth"] --> SEP["Cell separation"]
    SEP --> CONC["Concentration UF"]
    CONC --> CHROM["Chromatography purify"]
    CHROM --> POLISH["Polishing and formulation"]
    POLISH --> DRY["Sterile fill or freeze dry"]
    DRY --> PRODUCT["Purified product"]
```

Remember: DSP goes solids-out, then concentrate, then purify (usually by
chromatography), then polish and formulate - and because step yields
multiply, fewer high-yield steps beat many mediocre ones.
