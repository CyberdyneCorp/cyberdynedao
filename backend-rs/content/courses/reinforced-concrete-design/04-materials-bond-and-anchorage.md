# Materials, bond and anchorage

Reinforced concrete only works if the two materials **act together**. That
cooperation depends on the properties of each material and on the **bond**
that transfers force between them.

**Concrete** is classed by its characteristic cylinder strength **fck**
(e.g. C25, C30 - 25 or 30 MPa). Its tensile strength is small (roughly
**fctm ~ 0.3 * fck^(2/3)** in Eurocode/NBR terms) and unreliable, so in
ULS design we usually **ignore concrete in tension** and let steel carry
it. The modulus of elasticity grows with strength (Eci scales with the
square root of fck).

**Reinforcing steel** is classed by its characteristic yield strength
**fyk** (e.g. CA-50 at 500 MPa in Brazil, Grade 60 at 420 MPa in the USA).
It is modelled as **elastic-perfectly-plastic**: linear up to yield, then a
flat plateau. Its modulus **Es ~ 200 GPa** is essentially constant.

**Bond** is the shear stress at the steel-concrete interface that lets a
bar develop its force gradually along its length. Ribbed (deformed) bars
bond far better than smooth bars because the ribs bear mechanically on the
concrete. A bar must be embedded a sufficient **anchorage (development)
length** for it to reach yield without slipping:

```text
Basic anchorage length (NBR 6118 / EC2 form):
  lb = (phi / 4) * (fyd / fbd)

  phi = bar diameter
  fyd = design yield strength of steel
  fbd = design bond strength (depends on concrete, bar surface, position)

Worked example:
  phi = 16 mm,  fyd = 435 MPa,  fbd = 2.9 MPa (good bond, C25)
  lb = (16 / 4) * (435 / 2.9) = 4 * 150 = 600 mm

  So a 16 mm bar needs about 600 mm of straight embedment - or a hook
  or bend to shorten it.
```

If anchorage is too short the bar pulls out before yielding - a brittle,
unsafe failure. Hooks, bends and mechanical anchors shorten the straight
length needed.

```mermaid
graph TD
    C["Concrete strong in compression"] --> ACT["Act together via bond"]
    S["Steel strong in tension"] --> ACT
    ACT --> BOND["Bond stress transfers force"]
    BOND --> ANCH["Anchorage length develops yield"]
    ANCH --> OKA["Bar yields safely"]
    ANCH --> SHORT["Too short means pull out"]
    SHORT --> BRIT["Brittle failure"]
```

Remember: design leans on steel for tension and on bond to hand the force
over - no adequate anchorage, no reinforced concrete.
