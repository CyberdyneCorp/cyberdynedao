# Anatomy of a chemical process

Almost every chemical process, from an oil refinery to a beer brewery,
follows the same three-part **anatomy**: prepare the feed, react it, then
separate and finish the products. Learning to see this shape in any plant
is one of the most useful habits in the field.

The three stages:

1. **Feed preparation (upstream)** - get raw materials to the condition
   the reaction needs: purify, mix, heat, pressurize, grind. Bad feed
   preparation ruins everything downstream.
2. **Reaction** - the chemical heart of the process, where feed becomes
   product in a **reactor**. Temperature, pressure, catalyst and residence
   time set how far and how fast the reaction goes.
3. **Separation and purification (downstream)** - reactions are rarely
   complete or perfectly selective, so the reactor outlet is a mixture.
   Separation (distillation, filtration, extraction) pulls out the product
   and, crucially, **recycles** unreacted feed back to the reactor.

That **recycle** loop is a hallmark of good process design: it lets you
run the reactor at modest conversion per pass while still using almost all
the feed overall. A key definition:

```text
Conversion = (reactant consumed) / (reactant fed)

Example: ammonia synthesis converts only ~15 percent per pass, but by
recycling unreacted N2 and H2, overall use of the feed approaches
~98 percent. Low per-pass conversion, high overall utilization.
```

```mermaid
graph LR
    RAW["Raw materials"] --> PREP["Feed preparation"]
    PREP --> RXN["Reactor"]
    RXN --> SEP["Separation"]
    SEP --> PROD["Product"]
    SEP --> RECYCLE["Unreacted feed"]
    RECYCLE --> RXN
```

Remember: prepare, react, separate - with a recycle that turns modest
single-pass conversion into high overall efficiency. Spot these three
stages and any plant becomes readable.
