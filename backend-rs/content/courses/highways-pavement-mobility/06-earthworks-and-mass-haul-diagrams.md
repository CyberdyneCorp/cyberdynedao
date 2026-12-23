# Earthworks and mass-haul diagrams

Once the alignment is fixed, the ground rarely matches it. **Earthworks**
reshape the terrain: **cut** where you remove material (the road is below
the natural ground) and **fill** where you add it (the road is above).
The economic goal is to **balance cut and fill** so excavated material is
reused nearby instead of being dumped or imported.

A subtlety: soil changes volume when handled. **Bulking (swell)** makes
loose excavated soil occupy more than in place; **shrinkage** makes
compacted fill occupy less than the borrow it came from. A **shrinkage
factor** converts bank (in-place cut) volume to compacted fill volume.

The planning tool is the **mass-haul diagram**: cumulative earthwork
volume plotted along the road station by station. Cut is positive, fill
is negative.

```text
Mass-haul (worked mini-example, after shrinkage):

 Station   Cut(+)/Fill(-)   Cumulative
   0+000        0               0
   0+100      +400            +400   (cut)
   0+200      +300            +700   (peak - end of cut)
   0+300      -350            +350
   0+400      -350               0   (balance point)
   0+500      -200            -200   (fill exceeds cut -> borrow)

Reading it:
  - rising curve = cut zone,  falling curve = fill zone
  - a peak/valley marks the switch between cut and fill
  - where the curve crosses back to a previous level = the
    earthwork balances (haul from cut feeds the fill for free)
  - the curve ending below zero (-200) = a shortfall to be
    imported from a borrow pit
```

The horizontal distance material is moved is the **haul**; keeping haul
short is what saves money. Where the curve stays above the balance line,
cut is hauled forward into fill; where it dips below, you need **borrow**;
where it rises above available cut, you must **waste** the surplus.

```mermaid
graph LR
    ALIGN["Fixed alignment"] --> XSEC["Cross sections cut and fill"]
    XSEC --> SHRINK["Apply shrinkage factor"]
    SHRINK --> CUM["Cumulative volume"]
    CUM --> MHD["Mass haul diagram"]
    MHD --> BALANCE["Balance cut against fill"]
    BALANCE --> BORROW["Borrow where fill exceeds cut"]
    BALANCE --> WASTE["Waste where cut exceeds fill"]
```

Remember: earthworks are about moving the least material the shortest
distance - balance cut and fill, correct for shrinkage, and let the
mass-haul diagram show where to borrow or waste.
