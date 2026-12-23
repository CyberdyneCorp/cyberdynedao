
# Pharmacogenomics and personalised dosing

Patients respond differently to the same dose, and much of that variability is
**genetic**. **Pharmacogenomics** studies how inherited variants shape drug
response, mostly via metabolising enzymes, transporters and targets. The
canonical example is **CYP2D6**, which metabolises ~25% of drugs: copy-number and
sequence variants sort people into **poor, intermediate, extensive and
ultra-rapid metabolisers**. A codeine ultra-rapid metaboliser converts too much
prodrug to morphine (toxicity risk); a poor metaboliser gets no analgesia.

Other actionable pairs include **TPMT/NUDT15** (thiopurine toxicity),
**CYP2C19** (clopidogrel activation), **VKORC1/CYP2C9** (warfarin dosing) and
**HLA-B*57:01** (abacavir hypersensitivity — now genotyped before prescribing).
Consortia like **CPIC** publish gene-drug dosing guidelines, turning a genotype
into a concrete dose recommendation — a core piece of precision medicine.

```mermaid
flowchart LR
  G[Patient genotype] --> P[Metaboliser phenotype]
  P --> PM[Poor: drug accumulates]
  P --> EM[Extensive: standard dose]
  P --> UM[Ultra-rapid: subtherapeutic / prodrug toxicity]
  PM --> Dose[Adjust dose or switch drug]
  UM --> Dose
```

**Next:** PK/PD modelling and simulation.
