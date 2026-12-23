# Hydrotreating and hydrocracking

Two conversion processes use **hydrogen** under pressure over a catalyst.
They share equipment ideas but aim at different things: one **cleans**,
the other **cleans and cracks**.

**Hydrotreating** (also hydroprocessing or HDS/HDN) removes contaminants
so a stream meets product specs and does not poison downstream catalysts.
Over a **cobalt-molybdenum** or **nickel-molybdenum** catalyst at roughly
300-400 degrees Celsius and 30-130 bar of hydrogen, sulfur leaves as
hydrogen sulfide, nitrogen as ammonia, and olefins are saturated:

```text
Hydrodesulfurization (HDS) of a thiol:

  R-SH  +  H2   ->   R-H  +  H2S

The H2S is stripped and sent to a Claus sulfur plant, which recovers
elemental sulfur and keeps SO2 emissions within regulation.
```

Deep hydrotreating is what makes today's **ultra-low-sulfur diesel**
(under 10-15 ppm sulfur) and clean gasoline possible.

**Hydrocracking** goes further: at higher pressure (100-200 bar) over a
**dual-function catalyst** (a metal for hydrogenation plus an acidic
zeolite for cracking), heavy vacuum gas oil is both cleaned and cracked
into lighter products. Because hydrogen is added as bonds break, the
products are saturated and clean - excellent jet and diesel. Hydrocracking
is flexible: shift severity to swing the product slate toward more diesel
or more naphtha.

The contrast with FCC: FCC **rejects carbon** (makes coke, produces
olefins, needs little hydrogen); hydrocracking **adds hydrogen** (no coke,
saturated products, hungry for hydrogen).

```mermaid
graph TD
    FEED["Sour distillate or VGO"] --> H2IN["Add hydrogen under pressure"]
    H2IN --> RX["Catalytic reactor"]
    RX --> CLEAN["Cleaned product"]
    RX --> H2S["Hydrogen sulfide to sulfur plant"]
    RX --> NH3["Ammonia"]
    RX --> CRACK["Hydrocracking splits heavy to light"]
    CRACK --> DIESEL["Clean diesel and jet"]
```

Remember: hydrotreating uses hydrogen to strip sulfur and nitrogen to
meet clean-fuel specs; hydrocracking uses more hydrogen and an acidic
catalyst to also crack heavy feed into clean light products - the
hydrogen-adding counterpart to the carbon-rejecting FCC.
