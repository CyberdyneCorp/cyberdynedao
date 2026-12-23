# Molecular weight and its distribution

A synthetic polymer is never one chain length - it is a **distribution**
of lengths. Two averages summarize it, and their ratio measures its width.

- **Number-average molecular weight, Mn** - the total mass divided by the
  number of chains. It weights every chain equally, so short chains count
  as much as long ones. It governs properties that depend on the number of
  molecules (e.g. colligative effects, chain-end concentration).
- **Weight-average molecular weight, Mw** - each chain is weighted by its
  own mass, so long chains dominate. It governs melt viscosity and
  mechanical strength. Always **Mw >= Mn**.

Their ratio is the **dispersity** (formerly polydispersity index):

```text
Dispersity  D = Mw / Mn        (D >= 1)

D = 1.0   perfectly uniform (only living/anionic or nature achieve this)
D ~ 1.1   controlled/living radical polymerization
D ~ 2     ideal step-growth (Flory most-probable distribution)
D = 2-30  typical free-radical / commodity polymers
```

Worked averages for a tiny 3-population sample:

```text
Sample: 10 chains of 1,000 g/mol,  10 of 10,000,  10 of 100,000

Mn = sum(Ni*Mi) / sum(Ni)
   = (10*1000 + 10*10000 + 10*100000) / 30
   = 1,110,000 / 30 = 37,000 g/mol

Mw = sum(Ni*Mi^2) / sum(Ni*Mi)
   = (10*1000^2 + 10*10000^2 + 10*100000^2) / 1,110,000
   = 1.0101e11 / 1.11e6 = 91,000 g/mol

D = Mw/Mn = 91,000 / 37,000 = 2.46
```

Molecular weight is measured by **size-exclusion (gel-permeation)
chromatography (SEC/GPC)**, or estimated from **dilute-solution
viscosity** via the **Mark-Houwink** equation, which links intrinsic
viscosity to a viscosity-average molecular weight:

```text
Mark-Houwink:  [eta] = K * M_v^a
    K, a are constants for a given polymer/solvent/temperature
    a is typically 0.5 (theta solvent) to 0.8 (good solvent)
```

```mermaid
graph LR
    DIST["Chain-length distribution"] --> MN["Mn counts chains"]
    DIST --> MW["Mw weights by mass"]
    MN --> D["Dispersity Mw over Mn"]
    MW --> D
    DIST --> GPC["Measured by GPC or SEC"]
    GPC --> PROP["Predicts viscosity and strength"]
```

Remember: Mn counts molecules, Mw is dominated by the big ones, and their
ratio D tells you how broad the distribution is - which is what controls
processing and strength.
