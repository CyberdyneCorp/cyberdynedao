# Fresh concrete - workability, slump and placing

Before it hardens, concrete has to be **transported, placed, and compacted**
into the forms around the reinforcement. **Workability** is how easily it can
be handled and consolidated without **segregation** (coarse aggregate settling
out) or **bleeding** (water rising to the surface). Too stiff and it will not
fill the forms; too wet and it segregates and loses strength.

The everyday field measure is the **slump test** (ABNT NBR NM 67 / ASTM C143):
fill a standard cone in layers, rod each, lift the cone, and measure how far the
concrete slumps down.

```text
Slump test (Abrams cone: 300 mm high):
    slump = 300 mm - height of the slumped concrete

Rough guidance:
    25-75 mm    stiff        (pavements, heavily compacted)
    75-150 mm   plastic      (normal reinforced sections)
    > 150 mm    flowing      (congested rebar, or with plasticizers)
```

The key trap: you can always add water to make concrete flow more easily, but
**adding water raises the w/c ratio and destroys strength and durability**. The
correct way to gain workability without more water is a **water-reducer /
superplasticizer** admixture. This tension - flowability now versus strength
later - is why fresh-concrete control matters so much.

Placing discipline that protects quality:

- **Do not add water on site** to a stiff truck - re-dose with plasticizer.
- **Compact** with vibration to remove entrapped air (each 1% of trapped air
  costs roughly 5% strength), but do not over-vibrate (segregation).
- **Avoid drop segregation** - do not free-fall concrete from a great height.
- **Watch the initial set** - place and finish before the concrete stiffens.

```mermaid
graph LR
    BATCH["Batch and mix"] --> TRANS["Transport truck mixer"]
    TRANS --> SLUMP["Slump test acceptance"]
    SLUMP --> PLACE["Place in forms"]
    PLACE --> COMPACT["Compact by vibration"]
    COMPACT --> FINISH["Finish surface"]
    SLUMP --> REJECT["Out of spec re dose admixture"]
```

Remember: workability is set at the batch plant, verified by slump, and
protected on site. When it needs to flow more, reach for a superplasticizer -
never the hose.
