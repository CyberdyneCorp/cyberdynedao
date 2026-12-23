# Industrial microbiology and enzymes

Industrial bioprocesses run on a handful of well-characterized
**biocatalysts**. The workhorses are microbes - *Escherichia coli* and
*Bacillus* for proteins and enzymes, *Saccharomyces cerevisiae* (baker's
yeast) for ethanol, *Aspergillus* moulds for citric acid and enzymes,
*Penicillium* for antibiotics - plus mammalian **CHO cells** for complex
therapeutic proteins. The organism is selected, and often genetically
engineered, to overproduce one target.

The catalyst may be the **whole cell** (fermentation) or an **isolated
enzyme** (biocatalysis). Enzymes are proteins that accelerate one
reaction with high **specificity** under mild conditions - near neutral
pH, moderate temperature. They are classified by the reaction they run
(oxidoreductases, transferases, hydrolases, lyases, isomerases, ligases).

Enzyme rate is usually described by **Michaelis-Menten** kinetics: rate
rises with substrate until the enzyme saturates at a maximum, `Vmax`.
`Km` is the substrate concentration giving half of `Vmax` - a measure of
affinity.

```text
Michaelis-Menten rate:

        Vmax * [S]
  v  =  -----------
         Km + [S]

  v     = reaction rate
  Vmax  = maximum rate (all enzyme saturated)
  Km    = substrate at which v = Vmax/2 (affinity)
  [S]   = substrate concentration

Worked example: Vmax = 2.0 mmol/(L.min), Km = 5.0 mmol/L, [S] = 10 mmol/L
  v = 2.0 * 10 / (5.0 + 10) = 20 / 15 = 1.33 mmol/(L.min)
```

Cells are held in a working stock - a **cell bank** (a master bank and a
working bank of frozen vials) - so every production run starts from the
same genetic material. A run begins by reviving one vial and growing it
up through a **seed train** of ever-larger flasks and seed reactors.

```mermaid
graph LR
    BANK["Frozen cell bank"] --> VIAL["Revive one vial"]
    VIAL --> FLASK["Shake flask"]
    FLASK --> SEED["Seed reactor"]
    SEED --> PROD["Production reactor"]
    PROD --> PRODUCT["Product enzyme or cells"]
```

Remember: pick the right organism or enzyme, keep it consistent through a
cell bank, and describe enzyme rate with Michaelis-Menten kinetics.
