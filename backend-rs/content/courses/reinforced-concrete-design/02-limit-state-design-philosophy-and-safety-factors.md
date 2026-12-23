# Limit-state design philosophy and safety factors

A **limit state** is a condition beyond which a structure no longer meets
a design requirement. Two families matter:

- **Ultimate Limit States (ULS)** - collapse, rupture, loss of
  equilibrium, buckling. Getting these wrong risks lives.
- **Serviceability Limit States (SLS)** - excessive deflection, cracking,
  or vibration. These affect usability and durability, not immediate
  safety.

Rather than a single global factor of safety, limit-state design uses
**partial safety factors** applied separately to loads and to materials.
Loads are factored **up** and material strengths factored **down**, so the
design checks a deliberately pessimistic case.

On the **action** side, characteristic loads are increased:

- Permanent (dead) load factor: about **1.4** (NBR/EC2) or **1.2** (ACI).
- Variable (live) load factor: about **1.4** (NBR) or **1.6** (ACI/EC2).

On the **resistance** side, characteristic strengths are reduced by
material factors (gamma_m). Design values:

```text
Design concrete strength:  fcd = fck / gamma_c,  gamma_c = 1.4  (NBR/EC2)
Design steel strength:     fyd = fyk / gamma_s,  gamma_s = 1.15 (NBR/EC2)

Worked example (NBR 6118):
  fck = 30 MPa  ->  fcd = 30 / 1.4  = 21.4 MPa
  fyk = 500 MPa ->  fyd = 500 / 1.15 = 434.8 MPa

Design condition (ULS):   Sd <= Rd
  where Sd = effect of factored loads
        Rd = resistance from design material strengths
```

ACI 318 packages this differently: it multiplies the nominal resistance by
a **strength-reduction factor phi** (e.g. 0.90 for tension-controlled
flexure) instead of dividing each material strength, but the intent is the
same - keep demand comfortably below capacity.

```mermaid
graph LR
    LK["Characteristic loads"] --> LF["Multiply by load factors"]
    LF --> SD["Design load effect Sd"]
    MK["Characteristic strengths"] --> MF["Divide by material factors"]
    MF --> RD["Design resistance Rd"]
    SD --> CHK{"Is Sd less than Rd"}
    RD --> CHK
    CHK -->|"yes"| OK["Safe"]
    CHK -->|"no"| NG["Redesign"]
```

Remember: safety is distributed - factor the loads up, factor the
strengths down, then require demand to stay below capacity for every limit
state.
