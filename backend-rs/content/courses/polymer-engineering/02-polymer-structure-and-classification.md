# Polymer structure and classification

A **polymer** is a large molecule (a macromolecule) built from many
repeating units called **mers**, joined by covalent bonds. The small
molecule that supplies each repeat unit is a **monomer**; the number of
repeat units in a chain is the **degree of polymerization**, n. Ethylene
(the monomer) polymerizes into **polyethylene**, -(CH2-CH2)n-.

Polymers are classified along several independent axes:

- **Backbone chemistry** - **homopolymer** (one repeat unit) versus
  **copolymer** (two or more). Copolymers can be random, alternating,
  block, or graft depending on how the units are sequenced.
- **Chain architecture** - **linear**, **branched**, or **crosslinked**
  (a network). More branching and crosslinking restrict chain motion.
- **Thermal behaviour** - a **thermoplastic** softens and flows on
  heating and can be reshaped repeatedly; a **thermoset** forms a
  permanent crosslinked network that chars rather than melts; an
  **elastomer** is a lightly crosslinked rubber that recovers its shape.
- **Order** - regions can be **amorphous** (tangled, random coil) or
  **semicrystalline** (chains folded into ordered lamellae). Most
  crystallizable polymers are only partly crystalline.

**Tacticity** - the stereochemistry of side groups along the chain -
strongly affects crystallinity: **isotactic** and **syndiotactic**
polypropylene crystallize and are useful; **atactic** polypropylene is a
soft tacky material.

```mermaid
graph TD
    P["Polymers"] --> ARCH["Architecture"]
    P --> THERM["Thermal behaviour"]
    ARCH --> LIN["Linear"]
    ARCH --> BR["Branched"]
    ARCH --> NET["Crosslinked network"]
    THERM --> TP["Thermoplastic reshapeable"]
    THERM --> TS["Thermoset permanent"]
    THERM --> EL["Elastomer rubbery"]
```

A worked example - degree of polymerization from molar masses:

```text
Degree of polymerization
    n = M_polymer / M_repeat_unit

Polyethylene chain of M = 140,000 g/mol
Repeat unit CH2-CH2  ->  M_repeat = 28 g/mol

    n = 140,000 / 28 = 5,000 repeat units per chain
```

Remember: the same atoms give wildly different materials - what changes is
the architecture, the thermal class, and the degree of order.
