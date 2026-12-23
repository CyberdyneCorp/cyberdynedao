# Pavement materials and asphalt binders

A pavement is a **layered structure** and each layer does a job. From the
top down in a flexible pavement: a **surface (wearing) course** of asphalt
concrete, a **base** and **sub-base** of graded granular material, all
resting on the compacted **subgrade** (the natural soil). Loads spread
downward through the layers so the weak subgrade only sees a small stress.

**Asphalt concrete** is a mix of **aggregate** (about 95% by mass -
crushed stone and sand, well graded so particles interlock) bound by
**asphalt binder (bitumen)** - the black, viscoelastic glue (about 5% by
mass). The binder is the key variable: it is a **viscoelastic** material,
behaving like a stiff solid when cold or under fast traffic and like a
viscous liquid when hot or under slow load.

Two failures drive binder selection at the two temperature extremes:

- **Rutting** (permanent deformation) in hot weather - the binder must be
  **stiff enough** not to flow.
- **Thermal / fatigue cracking** in cold weather - the binder must be
  **soft enough** not to become brittle.

The modern **Superpave PG (Performance Grade)** system names a binder by
the pavement temperatures it must survive:

```text
Reading a Superpave grade:  PG 64-22

   PG 64 - 22
      |     |
      |     +--  lowest pavement temperature it resists = -22 C
      |          (guards against thermal cracking)
      +--------  highest pavement temperature it resists = +64 C
                 (guards against rutting)

A hotter climate -> higher first number (e.g. PG 70-16)
A colder climate -> lower  second number (e.g. PG 58-34)
Polymer modification widens the useful range (e.g. PG 76-22).
```

In Brazil, DNIT specifies binders by penetration/viscosity grades (for
example CAP 50/70) with similar intent. Either way, the binder is chosen
to the site climate and traffic.

```mermaid
graph TD
    SURF["Asphalt surface course"] --> BASE["Granular base"]
    BASE --> SUBBASE["Sub base"]
    SUBBASE --> SUBGRADE["Compacted subgrade"]
    BINDER["Asphalt binder viscoelastic"] --> HOT["Stiff enough resists rutting"]
    BINDER --> COLD["Soft enough resists cracking"]
    HOT --> PG["Performance grade selection"]
    COLD --> PG
```

Remember: the pavement spreads load through graded layers, and the asphalt
binder is a viscoelastic material graded (PG or penetration) to be stiff
in heat and soft in cold for the site.
