# Sterile and biologics manufacturing

Some medicines are injected, and some are made by living cells. Both raise
the stakes beyond solid dose: an injectable that bypasses the gut must be
**sterile** and free of pyrogens, and a **biologic** (a protein, antibody,
or vaccine) is a large, fragile molecule made by biology rather than
chemistry.

**Sterile manufacturing** aims for the absence of viable microorganisms.
Two philosophies:

- **Terminal sterilization** - fill the product, then sterilize the sealed
  container (e.g. steam autoclave). Preferred when the product survives it,
  because you sterilize the final unit.
- **Aseptic processing** - sterilize components separately and assemble
  under conditions that keep microbes out, because the product (a protein)
  cannot survive terminal heat. Riskier - it relies on maintaining
  sterility, verified by **media fills** and monitored **cleanroom grades**
  (ISO 14644 / EU GMP Annex 1 Grades A to D).

```text
EU GMP Annex 1 cleanroom grades (particle and activity):

  Grade A   Critical zone - filling, aseptic connections (laminar flow)
  Grade B   Background to Grade A during aseptic processing
  Grade C   Less critical preparation steps
  Grade D   Clean support areas

  Rule: the most critical operation (open product) is in Grade A.
```

**Biologics** are made by **bioprocessing**, split into upstream and
downstream:

- **Upstream** - engineer cells (often CHO mammalian cells) to express the
  protein, grow them in a **bioreactor** (fed with media, controlled for
  pH, dissolved oxygen, temperature) until they secrete the product.
- **Downstream** - **purify** the protein from the messy broth, typically
  by a train of **chromatography** steps (Protein A affinity capture, then
  polishing) plus **viral clearance** and filtration.

```mermaid
graph LR
    CELL["Engineered cell line"] --> BIO["Bioreactor upstream"]
    BIO --> HARV["Harvest and clarify"]
    HARV --> CAP["Protein A capture"]
    CAP --> POL["Polishing chromatography"]
    POL --> VIRAL["Viral clearance and filtration"]
    VIRAL --> FILL["Sterile fill finish"]
```

Because a biologic's identity is inseparable from *how it is made*, the
process defines the product - small changes can alter the molecule's
folding, glycosylation, or activity. This is why a copy is a
**biosimilar**, not a generic: you cannot make an identical copy without
the originator's exact process.

A quick sterility-assurance idea:

```text
Sterility Assurance Level (SAL):

  SAL = probability that a unit is non-sterile after processing.
  Standard target for terminal sterilization: SAL = 1e-6
  i.e. no more than 1 non-sterile unit per 1,000,000 units.

  You cannot test this in by sampling - it is assured by validating
  the sterilization or aseptic process, not by end-product testing.
```

Remember: injectables demand sterility assured by process design, and
biologics are defined by their manufacturing process - upstream cell
culture, downstream purification, then sterile fill-finish.
