# Drug-likeness and Lipinski's Rule of Five

In 1997, Christopher Lipinski analysed orally active drugs and noticed that poor
absorption is more likely when a molecule violates **two or more** of four
simple limits — the **Rule of Five** (the numbers are multiples of 5):

- molecular weight **≤ 500** Da
- calculated **logP ≤ 5** (lipophilicity)
- hydrogen-bond **donors ≤ 5**
- hydrogen-bond **acceptors ≤ 10**

The intuition: very large, very greasy, or heavily hydrogen-bonding molecules
struggle to cross membranes passively. Later refinements added **rotatable bonds
≤ 10** and **polar surface area (PSA) ≤ 140 Å²** (Veber's rules) for good oral
bioavailability.

```mermaid
flowchart TB
  M[Molecule] --> R1{MW <= 500?}
  M --> R2{logP <= 5?}
  M --> R3{HBD <= 5?}
  M --> R4{HBA <= 10?}
  R1 --> S[<= 1 violation -> drug-like]
  R2 --> S
  R3 --> S
  R4 --> S
```

These are **filters, not laws**: many successful drugs (antibiotics, natural
products, "beyond Rule of Five" compounds) break them. They are a fast, cheap
first triage in early discovery, not a verdict.

**Next:** why solubility is the gatekeeper of absorption.
