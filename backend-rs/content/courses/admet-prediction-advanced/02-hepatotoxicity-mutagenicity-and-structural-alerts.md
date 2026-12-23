# Hepatotoxicity, mutagenicity and structural alerts

The liver concentrates and metabolizes drugs, so it is the most common site of
drug toxicity. **Drug-induced liver injury (DILI)** is a leading cause of
withdrawals and is hard to predict because it is often **idiosyncratic** —
dependent on reactive metabolites, immune response and patient factors.

A key mechanism is bioactivation to a **reactive metabolite** that covalently
binds proteins or DNA. Certain substructures — **structural alerts** (or
"toxicophores") — flag this risk: nitroaromatics, anilines, michael acceptors,
epoxides, quinones. Expert systems like **DEREK** encode such alerts as rules.

```mermaid
flowchart TB
  D[Drug] --> B[Bioactivation / CYP]
  B --> RM[Reactive metabolite]
  RM --> Cov[Covalent protein binding]
  RM --> DNA[DNA adduct -> mutagenicity]
  Cov --> Tox[Hepatotoxicity]
```

For **mutagenicity**, the **Ames test** (bacterial reverse mutation) is the
regulatory standard; **ICH M7** allows two complementary **(Q)SAR** systems
(one expert/rule-based, one statistical) to assess impurities in place of
testing. Tools such as **Toxtree** and **VEGA** implement these.

Caveat: structural alerts are *sensitive but not specific* — many safe drugs
contain alerting groups that are detoxified before harm. Alerts prioritize
follow-up; they are not convictions, and context (dose, exposure, metabolism)
decides actual risk.

**Next:** deep learning for toxicity and ADMET.
