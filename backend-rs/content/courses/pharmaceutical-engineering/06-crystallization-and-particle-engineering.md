# Crystallization and particle engineering

**Crystallization** is how most APIs are purified and isolated as a solid.
It is the single most important unit operation in drug substance
manufacturing, because it sets not only purity but the **solid-state
properties** that control how the final medicine behaves: particle size,
shape, and **polymorphic form**.

The driving force is **supersaturation** - a solution holding more solute
than its equilibrium solubility. You create it by cooling, by evaporating
solvent, or by adding an **antisolvent** in which the API is poorly
soluble. Supersaturated solution then does two things:

- **Nucleation** - new crystals form (spontaneously, or seeded).
- **Growth** - existing crystals get larger.

The balance between them sets the particle size distribution. Too much
uncontrolled nucleation gives fine, hard-to-filter powder; controlled
growth from **seed** crystals gives larger, uniform particles.

```mermaid
graph TD
    SOL["Solution at equilibrium"] --> SS["Create supersaturation"]
    SS --> NUC["Nucleation new crystals"]
    SS --> GRO["Growth of crystals"]
    NUC --> PSD["Particle size distribution"]
    GRO --> PSD
    PSD --> FILT["Filter and dry"]
```

**Polymorphism** is the ability of the same molecule to pack into
different crystal lattices. Different polymorphs can have different
solubility, dissolution rate, stability, and bioavailability - so the
**wrong form can change how the drug works**. The infamous case is
ritonavir, where a more stable, less soluble form appeared and disrupted
supply. You must identify and reliably produce the intended form.

**Particle engineering** matters downstream: particle size affects
dissolution (and therefore bioavailability), flow, and content uniformity
in a tablet. If crystallization cannot deliver the target size, **milling**
(reducing size) or **granulation** (building it up) follows.

A simple crystallization yield from a solubility curve:

```text
Cool crystallization mass balance (single component, ideal):

  Solute in solution initially:  C_hot  x  V   (g)
  Solute remaining dissolved:    C_cold x  V   (g)
  Crystal yield  =  (C_hot - C_cold) x V

Example:
  V = 100 L, solubility at 60 C = 250 g/L, at 5 C = 40 g/L
  Yield = (250 - 40) g/L x 100 L = 21000 g = 21.0 kg of crystals
  Recovery = (250 - 40) / 250 = 84 percent
```

Remember: crystallization is not just purification - it is where you
engineer purity, particle size, and the polymorphic form that determines
whether the medicine performs as designed.
