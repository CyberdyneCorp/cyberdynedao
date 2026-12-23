# Timber properties and grading

Timber is a **natural, anisotropic** material, and that shapes every
design rule. Wood is made of fibres (cells) aligned along the grain, so
it is strong when loaded **parallel to the grain** and much weaker
**perpendicular** to it - compression perpendicular to grain can crush at
a fraction of the parallel strength. It is also **hygroscopic**: it
absorbs and releases moisture, swelling and shrinking, and its strength
and stiffness fall as moisture rises.

Because it grows rather than being manufactured, each piece varies -
**knots, slope of grain, density, and defects** all affect strength. So
timber is sorted by **strength grading**, either **visual** (a grader
inspects knots and grain) or **machine** (each piece is flexed to measure
stiffness, which correlates with strength). Grading assigns a **strength
class** with characteristic values:

- Softwoods: European classes **C14 ... C24 ... C30** (the number is the
  characteristic bending strength f_m,k in MPa).
- Hardwoods: classes **D30 ... D70**.
- Brazil, NBR 7190: classes such as **C20, C30, C40 / C60** for
  coniferous and dicotyledonous species.

Two factors are unique to timber design and multiply the strength:

- **Load duration (k_mod)** - wood is weaker under **long-term** load
  (creep and time-dependent failure). k_mod ranges roughly 0.5
  (permanent) to 1.1 (very short / instantaneous).
- **Moisture / service class** - k_mod also drops in wetter service
  classes (1 dry indoor, 2 covered, 3 exposed).

Design strength (Eurocode 5 form):

`f_d = k_mod * f_k / gamma_M`

```mermaid
graph TD
    TREE["Natural timber"] --> ANISO["Anisotropic grain direction"]
    ANISO --> PARA["Strong parallel to grain"]
    ANISO --> PERP["Weak perpendicular to grain"]
    TREE --> VARY["Knots density defects vary"]
    VARY --> GRADE["Strength grading visual or machine"]
    GRADE --> CLASS["Strength class C24 C30 D40"]
    CLASS --> FD["Design strength f_d"]
    FD --> KMOD["kmod load duration and moisture"]
```

Worked example - design bending strength of a C24 beam:

```text
Grade C24 softwood:  characteristic bending strength f_m,k = 24 MPa
Service class 1 (dry, indoors), medium-term load (e.g. imposed floor load).
From Eurocode 5 tables:
    k_mod   = 0.80   (medium-term, service class 1)
    gamma_M = 1.30   (solid timber)

Design bending strength:
    f_m,d = k_mod * f_m,k / gamma_M
          = 0.80 * 24 / 1.30
          = 14.8 MPa

Same timber under a PERMANENT load (k_mod = 0.60) instead:
    f_m,d = 0.60 * 24 / 1.30 = 11.1 MPa

The identical piece of wood is about 25% weaker in design just because
the load acts permanently - load duration is a first-class design
variable in timber, unlike steel.
```

Remember: timber is anisotropic and moisture-sensitive, sorted into
strength classes by grading; its design strength is the characteristic
value scaled by k_mod (load duration and moisture) - a factor steel has
no equivalent of.
