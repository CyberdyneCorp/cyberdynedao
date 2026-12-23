# Timber as a construction material

**Timber** is a natural, renewable structural material with an excellent
**strength-to-weight ratio**. Unlike steel or concrete it is
**anisotropic** - its properties depend on direction, because wood is a
bundle of fibres (cellulose tubes) aligned along the trunk.

That grain direction dominates everything:

- **Along the grain (parallel to fibres)** - strong in tension and
  compression; this is how you load a column or a beam's span.
- **Across the grain (perpendicular)** - much weaker; the fibres split
  and crush easily.

Timber is graded as **softwood** (conifers, e.g. pine - fast growing,
lighter) or **hardwood** (broadleaf, e.g. eucalyptus - denser, stronger).
Brazilian **NBR 7190** classifies structural species into strength classes
(the C classes for conifers, D classes for hardwoods).

The properties that control design and durability:

- **Moisture content** - the single most important variable. Green timber
  shrinks and warps as it dries; strength rises as moisture falls to the
  reference **12 percent**. Standards report strengths at 12 percent.
- **Density** - correlates strongly with strength and hardness.
- **Natural defects** - **knots**, splits and sloping grain reduce
  strength and must be limited by the grading rules.
- **Biological durability** - wood rots and is attacked by insects
  (termites, borers) and fungi; it needs **preservative treatment** (e.g.
  CCA) or naturally durable species for exterior use.

**Moisture content** is measured by oven-drying:

```text
Moisture content (oven-dry method, NBR 7190 / ASTM D4442)
---------------------------------------------------------
MC (%) = ((wet mass - oven dry mass) / oven dry mass) x 100

  wet mass (as received) .... 55.0 g
  oven-dry mass ............. 47.0 g
  MC = (55.0 - 47.0) / 47.0 x 100 = 17.0 %

Reference conditions:
  Fibre saturation point ~ 28 %  (above this, strength is minimum)
  Reference moisture     = 12 %  (strengths tabulated here)
  Green timber           > 30 %  (must be seasoned before use)
```

```mermaid
graph TD
    TREE["Timber natural fibres"] --> GRAIN["Anisotropic grain direction"]
    GRAIN --> PARA["Along grain strong"]
    GRAIN --> PERP["Across grain weak"]
    TREE --> MC["Moisture content key variable"]
    MC --> SEASON["Season to 12 percent"]
    TREE --> DUR["Durability"]
    DUR --> TREAT["Preservative treatment"]
```

Remember: timber is **anisotropic** - design along the grain - and its
strength and stability hinge on **moisture content**, so season it to the
reference 12 percent and protect it from decay.
