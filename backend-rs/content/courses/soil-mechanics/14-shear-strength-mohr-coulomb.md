# Shear strength (Mohr-Coulomb)

A soil fails not by crushing but by **shearing** - grains slide over one
another along a surface. The **Mohr-Coulomb failure criterion** gives the
shear strength available on any plane as a straight line in terms of
**effective** stress:

```text
Mohr-Coulomb (effective stress)
   tau_f = c' + sigma_n' * tan(phi')

   tau_f    = shear strength on the failure plane
   c'       = effective cohesion (intercept)
   phi'     = effective friction angle (slope of the line)
   sigma_n' = effective normal stress on the plane
```

The two parameters have physical meaning:

- **Friction angle phi'** - the frictional, interlocking resistance
  between grains. It dominates in **sands** (clean sand: c' ~ 0, phi' ~ 30
  to 40 degrees). More normal stress means more strength.
- **Cohesion c'** - a strength that exists at zero normal stress, from
  bonding and cementation in **clays**. A saturated clay loaded fast
  behaves as **undrained** with phi = 0 and strength su (the undrained
  shear strength).

We measure c' and phi' with the **direct shear**, **triaxial** or **vane**
tests, plotting Mohr circles at failure; the line tangent to them is the
**failure envelope**.

Worked example - a sandy soil, c' = 5 kPa, phi' = 32 degrees, on a plane
where sigma_n' = 100 kPa:

```text
tau_f = c' + sigma_n' * tan(phi')
      = 5 + 100 * tan(32 deg)
      = 5 + 100 * 0.625
      = 67.5 kPa    (shear strength available on that plane)
```

A stress state whose Mohr circle stays **below** the envelope is stable;
one that just **touches** it is at failure. This criterion underlies slope
stability, bearing capacity and earth-pressure analysis.

```mermaid
graph TD
    SOIL["Soil under load"] --> SHEAR["Fails by shearing on a plane"]
    SHEAR --> MC["Mohr Coulomb envelope"]
    MC --> COH["Cohesion c prime intercept"]
    MC --> FRIC["Friction angle phi prime slope"]
    COH --> STR["Shear strength tau f"]
    FRIC --> STR
    STR --> USE["Slopes bearing capacity earth pressure"]
```

Remember: tau_f = c' + sigma_n' * tan(phi'). Sands rely on friction (phi'),
clays add cohesion (c'), and strength is always taken in effective-stress
terms.
