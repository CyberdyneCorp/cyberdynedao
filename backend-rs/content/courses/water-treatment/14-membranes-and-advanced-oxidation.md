# Membranes and advanced oxidation

Conventional treatment handles most surface and groundwater, but modern
challenges - desalination, water reuse, and trace contaminants like
pesticides, pharmaceuticals and PFAS - push beyond it. Two advanced
families answer: **membranes** and **advanced oxidation processes (AOPs)**.

**Membranes** are thin barriers that let water pass while rejecting
contaminants by size and, for the tightest ones, charge. They form a
spectrum by pore size:

```text
Membrane spectrum (loosest to tightest):
  Microfiltration (MF)   ~0.1 um     removes particles, most bacteria
  Ultrafiltration (UF)   ~0.01 um    removes viruses, colloids, macromolecules
  Nanofiltration (NF)    ~0.001 um   removes divalent ions, softening, organics
  Reverse osmosis (RO)   dense film  removes monovalent salts - desalination

Reverse osmosis basics:
  Applied pressure must exceed osmotic pressure of the feed.
  Seawater osmotic pressure ~ 27 bar; RO runs at 55 to 70 bar.

Recovery:
  r = Q_permeate / Q_feed   (fraction recovered as clean water)
  Worked example: feed 1000 m3/d, permeate 450 m3/d
    r = 450 / 1000 = 0.45 = 45 percent
    concentrate (brine) = 550 m3/d must be managed
```

MF and UF are increasingly used *instead of* sand filters (a strong,
absolute barrier to *Cryptosporidium*); NF and RO handle dissolved salts and
organics. The price is **energy** (especially RO) and a **concentrate/brine**
stream to dispose of.

**Advanced oxidation processes (AOPs)** generate highly reactive **hydroxyl
radicals (OH.)** - a far stronger and less selective oxidant than chlorine
or even ozone - to destroy trace organic pollutants that other steps miss.
Common combinations: **ozone + hydrogen peroxide**, **UV + hydrogen
peroxide**, and UV/ozone. AOPs *mineralize* micropollutants (break them down
toward CO2 and water) rather than just moving them to another phase, which
is why they are central to potable reuse.

```mermaid
graph TD
    FEED["Feed water"] --> MEM{"Contaminant type"}
    MEM -->|"particles and microbes"| MFUF["MF or UF barrier"]
    MEM -->|"dissolved salts"| RO["NF or RO"]
    RO --> BRINE["Concentrate to manage"]
    FEED --> TRACE{"Trace organics"}
    TRACE -->|"yes"| AOP["AOP hydroxyl radicals"]
    AOP --> MIN["Micropollutants mineralized"]
    MFUF --> CLEAN["High quality water"]
    RO --> CLEAN
    MIN --> CLEAN
```

Remember: membranes reject by size and charge (MF/UF for particles and
microbes, NF/RO for dissolved salts), at an energy and brine cost; AOPs use
hydroxyl radicals to destroy trace organics. Together they enable
desalination and safe water reuse.
