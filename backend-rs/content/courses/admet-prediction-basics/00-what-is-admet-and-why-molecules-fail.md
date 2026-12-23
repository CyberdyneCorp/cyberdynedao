# What is ADMET and why molecules fail

A molecule can bind its target beautifully in a test tube and still fail as a
drug. To work, it must reach the target in the body at the right concentration,
stay long enough, and not poison the patient. **ADMET** captures these
properties: **A**bsorption, **D**istribution, **M**etabolism, **E**xcretion,
and **T**oxicity.

Historically, poor pharmacokinetics (ADME) caused roughly **40%** of clinical
failures before the 1990s. After the industry began screening ADMET early, that
share dropped — but **toxicity and lack of efficacy** now dominate attrition.
The lesson is the same: failing late is enormously expensive, so predicting
ADMET problems *early* and cheaply is hugely valuable.

```mermaid
flowchart LR
  A[Dose] --> B[Absorption]
  B --> C[Distribution]
  C --> D[Metabolism]
  D --> E[Excretion]
  C --> T[Toxicity?]
  C --> Eff[Reaches target]
```

The core tension: properties that help one ADMET dimension often hurt another.
A greasy molecule crosses membranes well (good absorption) but is poorly soluble
and prone to metabolism. ADMET is the art of balancing these trade-offs so a
molecule is **drug-like**, not just potent.

**Next:** the ADME journey, step by step.
