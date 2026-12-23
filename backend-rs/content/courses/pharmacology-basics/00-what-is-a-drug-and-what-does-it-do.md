
# What is a drug and what does it do

**Pharmacology** is the science of how chemicals interact with living systems.
A **drug** is any substance that, when applied to a biological system, alters
its function through a molecular interaction. Most drugs are small organic
molecules (under ~500 Da, per Lipinski's rules) but biologics — antibodies,
peptides, oligonucleotides — are increasingly important.

The discipline splits into two halves. **Pharmacodynamics** asks *what the drug
does to the body*: which target it binds, and the response that follows.
**Pharmacokinetics** asks *what the body does to the drug*: absorption,
distribution, metabolism and excretion (ADME). A useful drug needs both — the
right molecular action *and* the ability to reach its target at an effective,
safe concentration.

The central idea is **selectivity**: a good drug perturbs one target far more
than others. Most drugs act on four target classes — **receptors**, **enzymes**,
**ion channels** and **transporters**.

```mermaid
flowchart LR
  D[Drug molecule] --> PK[Pharmacokinetics: ADME]
  PK --> C[Concentration at target]
  C --> PD[Pharmacodynamics: binding + response]
  PD --> E[Therapeutic effect]
  PD --> AE[Adverse effect]
```

**Next:** how drugs recognise and bind their receptors.
