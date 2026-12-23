# Thermal and mechanical properties

How a plastic behaves in use is set by two transition temperatures and by
how its chains resist deformation.

- **Glass transition temperature, Tg** - the temperature below which the
  amorphous regions are a rigid, brittle **glass** and above which they
  become soft and rubbery. It is not melting; it is the onset of
  large-scale chain motion. Polystyrene has Tg near 100 C (rigid at room
  temperature); natural rubber has Tg near -70 C (rubbery at room
  temperature).
- **Melting temperature, Tm** - only **semicrystalline** polymers have a
  Tm, where the ordered crystalline regions melt. Amorphous polymers have
  only a Tg. Service temperature must respect both.

A useful rule of thumb links the two for many polymers:

```text
Tg/Tm rule of thumb (temperatures in KELVIN)
    Tg / Tm  ~  0.5 to 0.66  (symmetric ~ 0.5, asymmetric ~ 0.66)

Polypropylene: Tm = 170 C = 443 K
    estimate Tg ~ 0.6 * 443 = 266 K = -7 C   (measured ~ -10 C, good)
```

Mechanically, a polymer is **viscoelastic** - part solid-elastic, part
viscous-liquid - so response depends on temperature, time, and rate.
Basic stiffness comes from **Young's modulus** (Hooke's law) in the small,
elastic region:

```text
Young's modulus (elastic region)
    E = stress / strain = sigma / epsilon

A tensile bar: force 500 N over area 25 mm2, gauge length 50 mm,
extends 0.20 mm:
    sigma   = 500 / 25e-6  = 2.0e7 Pa = 20 MPa
    epsilon = 0.20 / 50    = 0.004
    E = 20 MPa / 0.004     = 5,000 MPa = 5.0 GPa
```

Because chains relax over time, a constant load gives increasing strain
(**creep**) and a constant strain gives falling stress (**stress
relaxation**) - both measured by **DMA** (dynamic mechanical analysis).
Standard tests include **ASTM D638** (tensile) and **ASTM D256** (Izod
impact). Adding crystallinity or crosslinks raises stiffness and heat
resistance but usually lowers toughness.

```mermaid
graph TD
    T["Temperature"] --> BEL["Below Tg glassy and brittle"]
    T --> BET["Between Tg and Tm rubbery"]
    T --> ABV["Above Tm melt flows"]
    BEL --> USE["Choose service window"]
    BET --> USE
    ABV --> USE
    USE --> VE["Viscoelastic creep and relaxation"]
```

Remember: Tg and Tm bound the service window, modulus sets stiffness, and
viscoelasticity means time and temperature always matter.
