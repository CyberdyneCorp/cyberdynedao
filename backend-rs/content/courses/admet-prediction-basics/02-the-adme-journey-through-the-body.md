# The ADME journey through the body

Follow an oral drug from tablet to elimination.

**Absorption.** The drug dissolves in the gut and crosses the intestinal
epithelium into the portal blood. Most small-molecule drugs cross by *passive
diffusion*, so lipophilicity and solubility both matter.

**Distribution.** Blood carries the drug to tissues. Much of it binds plasma
proteins (albumin); only the *free* fraction is active. Lipophilic drugs
partition into fat and tissues, giving a large **volume of distribution**.

**Metabolism.** The liver chemically modifies the drug — mostly **cytochrome
P450** enzymes (Phase I) and conjugation (Phase II) — usually making it more
water-soluble for excretion.

**Excretion.** The kidneys filter the drug (and metabolites) into urine; the
liver can excrete into bile. This clears the drug from the body.

```mermaid
flowchart LR
  G[Gut] -->|absorption| Bl[Blood]
  Bl --> Ti[Tissues]
  Bl --> Li[Liver / metabolism]
  Li --> Ki[Kidney]
  Ki --> Ur[Urine]
```

A crucial twist: drug absorbed from the gut passes through the liver *before*
reaching general circulation. This **first-pass metabolism** can destroy much of
an oral dose before it ever acts.

**Next:** the curve that summarises this — concentration over time.
