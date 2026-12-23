
# The four domains and the V-model

A mechatronic product lives in four overlapping domains. **Mechanical** supplies structure, kinematics and the load path. **Electrical/electronic** supplies power and the analog/digital signal hardware. **Control** supplies the algorithms that make behaviour stable and accurate. **Computing** supplies the embedded software, communication and timing. Real designs sit in the *intersection* — a motor mount is mechanical, but its stiffness sets the resonance the controller must avoid.

Development is commonly organised with the **V-model** (VDI 2206, the design methodology standard for mechatronic systems): the left arm decomposes requirements into system, then domain-specific design; the bottom is implementation; the right arm integrates and verifies upward against each left-arm level.

```mermaid
flowchart TB
  R[Requirements] --> SD[System design]
  SD --> DD[Domain design: mech / elec / SW]
  DD --> IMP[Implementation]
  IMP --> UT[Unit / module test]
  UT --> SI[System integration]
  SI --> VV[Verification vs requirements]
```

The lesson of the V-model is that **integration is designed in, not bolted on**: interfaces, signal ranges and timing budgets are agreed during system design so the domains can be built in parallel and meet cleanly. Skipping system-level design is the classic cause of a mechatronic project that "works on the bench" but fails as a whole.

**Next:** signals — the language shared across the domains.
