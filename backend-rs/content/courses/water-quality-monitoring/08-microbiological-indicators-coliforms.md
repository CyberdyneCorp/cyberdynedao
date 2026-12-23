# Microbiological indicators - coliforms

Testing water for every possible pathogen is impractical, so we use
**indicator organisms** - bacteria whose presence signals fecal
contamination and thus the possible presence of pathogens.

The classic indicators are **coliforms**:

- **Total coliforms** - a broad group, some naturally in soil and plants;
  useful for treatment integrity but not specific to fecal pollution.
- **Fecal (thermotolerant) coliforms** - grow at 44.5 C; a tighter signal
  of warm-blooded fecal input.
- **Escherichia coli (E. coli)** - a specific member of the fecal group
  and the **preferred indicator** of recent fecal contamination.

Good indicators share traits: present when pathogens are, absent when
water is clean, more numerous and hardier than the pathogens, easy to
detect, and harmless themselves.

Standards are strict. The **WHO** guideline for drinking water is **zero
E. coli per 100 mL**. For recreational and raw waters, CONAMA 357 sets
class limits in **coliforms per 100 mL**. Counts are reported as **Most
Probable Number (MPN)** from multiple-tube fermentation, or as **Colony
Forming Units (CFU)** from membrane filtration:

```text
Membrane filtration count:

CFU / 100 mL = (colonies counted / volume filtered in mL) * 100

Worked example:
  colonies counted = 48
  volume filtered  = 50 mL
  CFU/100 mL = (48 / 50) * 100 = 96 CFU/100 mL

Count plates with 20-80 (ideally 20-60) colonies for reliability;
dilute high-load samples so counts fall in that window.
```

```mermaid
graph TD
    SAMPLE["Water sample"] --> FILTER["Membrane filtration"]
    FILTER --> INCUBATE["Incubate on selective medium"]
    INCUBATE --> COUNT["Count coliform colonies"]
    COUNT --> CFU["Report CFU per 100 mL"]
    CFU --> COMPARE["Compare to WHO and CONAMA limits"]
    COMPARE --> DECISION["Safe or contaminated"]
```

Remember: we test indicators, not every pathogen; E. coli is the gold
standard for fecal contamination, and results are compared as CFU or MPN
per 100 mL against strict health-based limits.
