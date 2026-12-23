
# Vaccines and mRNA platforms

A **vaccine** primes adaptive immunity safely, generating memory so a real
infection triggers a fast, strong secondary response. Platforms span
**live-attenuated** (MMR), **inactivated** (polio IPV), **subunit/conjugate**
(HBV surface antigen, pneumococcal conjugate), **viral-vector** (adenovirus), and
**mRNA**.

```mermaid
flowchart LR
  ANT["Antigen design (e.g. stabilized spike)"] --> MRNA["mRNA encodes antigen"]
  MRNA --> LNP["Lipid nanoparticle delivery"]
  LNP --> CELL["Host cell translates antigen"]
  CELL --> APC["APC presents on MHC"]
  APC --> RESP["B + T memory generated"]
```

**mRNA vaccines** deliver nucleoside-modified, **LNP**-encapsulated mRNA that the
host translates into antigen (e.g. prefusion-stabilised spike), engaging both
antibody and T-cell arms. Advantages: rapid design, no live pathogen, scalable.
**Adjuvants** (alum, MF59, the LNP itself) supply the innate "danger" signal
needed for strong adaptive priming.

**Vaccine efficacy** is $VE = 1 - RR$, where $RR$ is the risk ratio of disease in
vaccinated vs unvaccinated. Protective antibody often wanes over time, motivating
boosters; titres decay roughly exponentially after the peak:

```plot
{"title": "Antibody titer decay after vaccination", "xLabel": "months after peak", "yLabel": "titer (relative)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "waning immunity", "color": "#dc2626"}]}
```

**Next:** the instruments that measure all of this.
