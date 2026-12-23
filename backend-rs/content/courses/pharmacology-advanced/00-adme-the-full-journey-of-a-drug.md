
# ADME: the full journey of a drug

**ADME** — absorption, distribution, metabolism, excretion — is the integrated
fate of a drug. **Absorption** across membranes depends on lipophilicity,
ionisation (the Henderson-Hasselbalch balance of a drug's $pK_a$ against local
$pH$) and transporters; orally, bioavailability is cut by first-pass
metabolism. **Distribution** is governed by perfusion, plasma-protein binding
(albumin, α1-acid glycoprotein) and barriers like the **blood-brain barrier**,
whose P-glycoprotein efflux pumps keep many drugs out of the CNS.

**Metabolism** runs in two phases: **Phase I** (oxidation/reduction/hydrolysis,
mostly cytochrome P450) introduces or exposes a functional group; **Phase II**
(conjugation — glucuronidation, sulfation, acetylation, glutathione) attaches a
polar group to ease excretion. **Excretion** is mainly renal (glomerular
filtration, tubular secretion and reabsorption) and biliary, sometimes with
enterohepatic recycling.

```mermaid
flowchart LR
  A[Absorption: gut to blood] --> D[Distribution: tissues + protein binding]
  D --> M1[Phase I: CYP oxidation]
  M1 --> M2[Phase II: conjugation]
  M2 --> Ex[Excretion: renal + biliary]
```

**Next:** principles of toxicology.
