# Additives, blends and composites

Almost no plastic is used as the neat polymer. **Compounding** mixes in
**additives**, other polymers (**blends**), or reinforcements
(**composites**) to hit a cost and performance target.

**Additives** - small amounts that change behaviour:

- **Plasticizers** - small molecules (e.g. phthalates in PVC) that space
  chains apart, lowering Tg and making a rigid polymer flexible.
- **Stabilizers** - **antioxidants** and **UV/light stabilizers** that
  interrupt the free-radical degradation that heat and sunlight cause.
- **Fillers** - cheap particulates (calcium carbonate, talc) that cut cost
  and can stiffen the part.
- **Flame retardants**, **colorants**, **lubricants**, and **antistatics**
  for specific needs.

**Blends** mix two polymers. Most polymer pairs are **immiscible** (they
phase-separate), so a **compatibilizer** - often a block copolymer that
sits at the interface - is added to bond the phases and stop the blend
being brittle. HIPS (rubber-toughened polystyrene) and PC/ABS are famous
blends.

**Composites** disperse a stiff, strong **reinforcement** (glass or carbon
fibre, or particulate) in a polymer **matrix**. The matrix transfers load
into the fibres, which carry most of it. A first estimate of stiffness
along aligned continuous fibres is the **rule of mixtures**:

```text
Rule of mixtures - longitudinal modulus (Voigt, iso-strain)
    E_c = Vf * E_f + (1 - Vf) * E_m

Glass fibre E_f = 73 GPa,  epoxy matrix E_m = 3 GPa,  fibre fraction Vf = 0.5
    E_c = 0.5 * 73 + 0.5 * 3 = 38 GPa

Transverse (iso-stress) is much lower:
    1/E_t = Vf/E_f + (1-Vf)/E_m
    1/E_t = 0.5/73 + 0.5/3 = 0.0068 + 0.1667 = 0.1735
    E_t = 5.8 GPa
```

The huge gap between 38 GPa along the fibres and 5.8 GPa across them is
why composites are **anisotropic** and why fibre orientation is a design
variable.

```mermaid
graph TD
    NEAT["Neat polymer"] --> ADD["Add additives"]
    NEAT --> BL["Blend with another polymer"]
    NEAT --> CO["Reinforce as composite"]
    ADD --> PLAS["Plasticizers and stabilizers"]
    BL --> COMPAT["Needs a compatibilizer"]
    CO --> ROM["Rule of mixtures stiffness"]
    ROM --> ANI["Anisotropic by fibre direction"]
```

Remember: additives tune one polymer, blends marry two (usually needing a
compatibilizer), and composites add a reinforcement whose orientation
makes the part directionally strong.
