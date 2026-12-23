# Catalytic cracking and reforming

Distillation only separates what the crude already contains, and most
crudes yield more heavy gas oil than the market wants. **Conversion**
units break big molecules into smaller, more valuable ones, or rearrange
them for quality. Two workhorses do complementary jobs.

**Fluid Catalytic Cracking (FCC)** takes heavy vacuum gas oil and cracks
it into **gasoline** and light olefins over a hot **zeolite catalyst**
(faujasite / Y-zeolite). The catalyst circulates as a fine powder
(fluidized) between a **riser reactor**, where cracking happens in a few
seconds at about 500-540 degrees Celsius, and a **regenerator**, where
coke deposited on the catalyst is burned off - the burn also supplies the
heat the endothermic cracking needs. This coupling makes the FCC nearly
heat-balanced.

**Catalytic Reforming** does not crack for volume - it upgrades **heavy
naphtha into high-octane reformate** and, as a bonus, produces most of a
refinery's **hydrogen**. Over a platinum catalyst (Pt on alumina, often
Pt-Re, hence "Platforming"), low-octane paraffins and naphthenes are
converted to aromatics by **dehydrogenation** and **isomerization**:

```text
Reforming: methylcyclohexane -> toluene + 3 H2   (dehydrogenation)

  C7H14        ->    C7H8    +   3 H2
  RON ~ 71           RON 111       (byproduct hydrogen for hydrotreaters)
```

Aromatics have very high octane, so reformate is a key gasoline
blendstock - and the same aromatics are prized petrochemical feedstocks
(see the BTX lesson).

```mermaid
graph TD
    VGO["Vacuum gas oil"] --> RISER["FCC riser reactor"]
    RISER --> GASO["FCC gasoline and olefins"]
    RISER --> SPENT["Coked catalyst"]
    SPENT --> REGEN["Regenerator burns coke"]
    REGEN --> RISER
    NAP["Heavy naphtha"] --> REF["Catalytic reformer"]
    REF --> REFORMATE["High octane reformate"]
    REF --> H2["Hydrogen byproduct"]
```

Remember: FCC cracks heavy gas oil into gasoline and olefins with a
circulating zeolite catalyst that self-heats by burning its own coke;
reforming upgrades naphtha octane by making aromatics and hands the
refinery its hydrogen.
