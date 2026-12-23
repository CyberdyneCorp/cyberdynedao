# Polymer processing (extrusion, injection molding)

Turning pellets into products means **melting**, **shaping**, and
**solidifying** a polymer - and doing it fast, repeatably, and without
degrading the material. Two processes dominate.

**Extrusion** makes **continuous** profiles - pipe, sheet, film, fibre,
and wire coating. A rotating **screw** inside a heated barrel conveys,
melts (mostly by **shear heating**, not just the barrel heaters), mixes,
and pumps the melt through a shaped **die**. The screw has three zones -
**feed**, **compression** (melting), and **metering** (pressurizing). It
also feeds the pellet stream for injection molding and compounding.

**Injection molding** makes **discrete** parts (bottle caps, housings,
connectors) in a fast repeating cycle: plasticize melt in a
reciprocating-screw barrel, **inject** it under high pressure into a cooled
**mould**, **hold** pressure while it solidifies, **cool**, then **eject**.
Cooling usually dominates the cycle time.

```mermaid
graph LR
    PEL["Pellets in hopper"] --> FEED["Feed zone"]
    FEED --> COMP["Compression zone melts"]
    COMP --> MET["Metering zone pressurizes"]
    MET --> DIE["Extrusion through a die"]
    MET --> INJ["Injection into a mould"]
    DIE --> COOL["Cool and solidify"]
    INJ --> COOL
```

Polymer melts are **shear-thinning** (pseudoplastic): viscosity **falls**
as shear rate rises, which is what lets thick melts fill thin moulds. The
**power-law** model captures it:

```text
Power-law (Ostwald-de Waele) viscosity
    eta = K * (gamma_dot)^(n-1)      n < 1 for shear thinning

K = 10,000 Pa.s^n,  n = 0.4
    at gamma_dot = 10 /s:
        eta = 10000 * 10^(0.4-1) = 10000 * 10^(-0.6) = 2,512 Pa.s
    at gamma_dot = 1000 /s (in the die):
        eta = 10000 * 1000^(-0.6) = 10000 * 0.0158 = 158 Pa.s
```

A 16-fold jump in shear rate drops the viscosity to a fraction - the melt
flows easily where it is sheared hard. **Cooling time** often controls
throughput; for a plate of thickness L it scales as L squared:

```text
Injection cooling time (slab approximation)
    t_cool ~ (L^2 / (pi^2 * alpha)) * ln( (4/pi) * (T_melt - T_mould)/(T_eject - T_mould) )
    -> halving wall thickness cuts cooling time roughly fourfold
```

Common defects tie back to this physics: **warpage** from uneven cooling
and shrinkage, **short shots** from too little pressure or too-high
viscosity, and **degradation** from too much heat or residence time.
Simulators such as **Autodesk Moldflow** predict fill, pack, and warpage.

Remember: extrusion is continuous through a die, injection molding is a
discrete cyclic shot into a mould, and shear-thinning plus cooling govern
how well and how fast a part forms.
