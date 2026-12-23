# Coagulation and flocculation

Raw surface water is cloudy because it carries **colloids** - very fine
clay, silt and organic particles. They stay suspended because they carry
like (usually negative) surface charges that make them repel each other, so
they never settle on their own. **Coagulation** and **flocculation** fix
this in two linked steps.

**Coagulation** adds a **coagulant** - commonly aluminium sulphate (alum),
ferric chloride, or polyaluminium chloride (PAC) - and mixes it in
**rapidly**. The metal ions neutralize the particle charges and form
gelatinous metal-hydroxide precipitates, letting the destabilized colloids
begin to stick together. This is fast, high-energy mixing over seconds.

**Flocculation** follows with **slow, gentle** mixing for 20-40 minutes.
Gentle stirring promotes particle collisions so the tiny destabilized
particles grow into large, settleable **flocs** - without shearing them
apart.

The intensity of mixing is captured by the **velocity gradient G**:

```text
Velocity gradient:
  G = sqrt( P / (mu * V) )      [1/s]
    P  = power input [W]
    mu = dynamic viscosity of water [Pa.s]  (about 1.0e-3 at 20 C)
    V  = tank volume [m3]

Typical targets:
  Rapid mix (coagulation): G = 700 to 1000 1/s  (seconds)
  Flocculation:            G = 20 to 70 1/s     (20-40 min)

Worked example (flocculator):
  V = 300 m3, target G = 40 1/s, mu = 1.0e-3 Pa.s
  P = G^2 * mu * V = 40^2 * 1.0e-3 * 300 = 480 W
```

The right **coagulant dose** is found empirically with a **jar test** -
bench beakers dosed at different rates to see which produces the best
settling floc at the water's pH. Too little coagulant and colloids stay
dispersed; too much (overdosing) can restabilize them.

```mermaid
graph LR
    RAW["Raw water with colloids"] --> DOSE["Add coagulant"]
    DOSE --> RAPID["Rapid mix high G neutralize charge"]
    RAPID --> SLOW["Slow mix low G grow flocs"]
    SLOW --> FLOC["Settleable flocs"]
    JAR["Jar test"] --> DOSE
```

Remember: coagulation destabilizes the particles with fast mixing;
flocculation grows them into flocs with slow mixing. Get the dose from a
jar test.
