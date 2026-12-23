# Hazard versus risk

The single most misunderstood idea in the field is the difference between
hazard and risk. A **hazard** is the intrinsic ability of an agent to
cause harm - a property of the substance itself (mercury is toxic to the
nervous system; benzene is a carcinogen). A **risk** is the probability
that harm actually occurs given real-world **exposure** to that hazard.

The core relationship is simple to state:

**Risk = Hazard x Exposure**

A very hazardous substance locked in a sealed drum poses little risk,
because exposure is near zero. A mildly hazardous substance that everyone
drinks daily can pose a large risk. You cannot judge risk from hazard
alone - you must ask *how much*, *how often*, and *to whom*.

This distinction drives the whole four-step process. The first step,
**hazard identification**, asks *can this agent cause harm and what kind?*
The remaining steps quantify *how much*, under real exposure.

```mermaid
graph LR
    HAZID["Hazard identification"] --> DR["Dose response assessment"]
    HAZID --> EXP["Exposure assessment"]
    DR --> RC["Risk characterization"]
    EXP --> RC
    RC --> DEC["Risk management decision"]
```

A worked illustration of why exposure matters - two agents, same setting:

```text
Risk index = Hazard potency x Exposure (arbitrary units)

Agent A: highly toxic, potency = 100
         sealed, exposure  = 0.01
         risk index        = 100 x 0.01 = 1.0

Agent B: mildly toxic,  potency = 5
         daily contact, exposure = 2.0
         risk index        = 5 x 2.0   = 10.0

Conclusion: Agent B, though far less hazardous, poses ten times the
risk here because exposure dominates the product.
```

Regulators phrase this deliberately: a **hazard** classification (for
example a GHS pictogram, or a CONAMA list of priority pollutants) flags
what a substance *can* do; a **risk** assessment estimates what it *will*
do in a specific scenario. Managing risk means reducing the hazard, the
exposure, or both.

Remember: hazard is a property; risk is a probability that depends on
exposure. No exposure, no risk - however toxic the agent.
