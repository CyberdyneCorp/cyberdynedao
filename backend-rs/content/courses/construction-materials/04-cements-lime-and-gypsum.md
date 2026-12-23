# Cements, lime and gypsum

**Binders** are the materials that set and harden to glue aggregates into
a solid mass. The three classic mineral binders differ in *how* they
harden and *where* they belong.

**Portland cement** is the dominant binder. It is a **hydraulic** binder:
it reacts with water (**hydration**) and hardens even under water. Ground
clinker plus a little gypsum, its main compounds are C3S and C2S (which
give strength) and C3A and C4AF. Key facts:

- Sold by **strength class** - e.g. NBR 16697 CP II-32 or EN 197 CEM I
  42.5, where the number is the 28-day compressive strength in MPa.
- The **gypsum** added to clinker is a **set retarder** - without it the
  C3A would flash-set in minutes.
- Hydration is **exothermic**; mass concrete must manage this heat to
  avoid thermal cracking.

**Lime** comes from burning limestone to **quicklime** (CaO), then
**slaking** with water to **hydrated lime** (Ca(OH)2). Building lime is
mostly **air lime**: it hardens slowly by **carbonation** - reabsorbing
CO2 from the air - so it needs air, not submersion. It gives mortars
plasticity and the ability to "heal" fine cracks.

**Gypsum plaster** is calcined gypsum (CaSO4 hemihydrate). It sets fast by
rehydrating back to the dihydrate, gives a smooth finish, but is
water-soluble - so it is an **interior**, dry-environment material.

```mermaid
graph TD
    BIND["Mineral binders"] --> CEM["Portland cement"]
    BIND --> LIME["Lime"]
    BIND --> GYP["Gypsum plaster"]
    CEM --> HYD["Hydraulic sets with water"]
    LIME --> CARB["Air lime sets by carbonation"]
    GYP --> INT["Interior fast set water soluble"]
    HYD --> STR["Structural strength"]
    CARB --> PLAST["Plasticity and workability"]
```

A quick reference for where each binder belongs:

```text
Binder            Hardening        Water resistant?   Typical use
----------------  ---------------  -----------------  -------------------------
Portland cement   Hydration        Yes                Concrete, structural mortar
Air lime          Carbonation      No (needs air)     Renders, plasticizer
Gypsum plaster    Rehydration      No (interior)      Interior plaster, boards

Strength class reading: CP II-32  ->  ~32 MPa at 28 days
                        CEM I 42.5 ->  ~42.5 MPa at 28 days
```

Remember: **cement is hydraulic and structural, lime hardens in air and
adds workability, gypsum is a fast interior finish** - match the binder to
the exposure.
