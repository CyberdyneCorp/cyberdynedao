# Sustainable and biodegradable polymers

Most plastic is made from fossil feedstock, used briefly, and discarded -
so the field is shifting toward polymers that are **renewably sourced**,
**recyclable**, or **biodegradable**. These are three different ideas and
are easy to confuse.

- **Bio-based** - made from renewable feedstock (corn, sugarcane, cellulose)
  rather than oil. **Bio-polyethylene** is bio-based but chemically
  identical to fossil PE, so it is **not** biodegradable.
- **Biodegradable** - microbes can break the polymer down into water,
  CO2/CH4, and biomass under defined conditions. **PLA** (polylactic acid),
  **PHA**, and **PBAT** are biodegradable, but often only in **industrial
  composting** (about 58 C), not a home bin or the ocean.
- **Recyclable** - can be reprocessed. **Mechanical recycling** re-melts
  sorted plastic (PET, HDPE) but each cycle shortens chains and lowers
  quality (**downcycling**). **Chemical recycling** depolymerizes the
  polymer back to monomer for true circularity, at higher energy cost.

The **recycling codes** 1 to 7 identify resin; PET (1) and HDPE (2) are the
most widely recycled. A **life-cycle assessment (LCA)** is the honest way
to compare options, because a bioplastic can still lose if its farming and
composting footprint is high.

```mermaid
graph TD
    FEED["Feedstock choice"] --> FOSSIL["Fossil"]
    FEED --> BIO["Bio-based renewable"]
    USE["After use"] --> MECH["Mechanical recycle re-melt"]
    USE --> CHEM["Chemical recycle to monomer"]
    USE --> COMPOST["Industrial compost if biodegradable"]
    MECH --> DOWN["Quality drops downcycling"]
    CHEM --> CIRC["Closes the loop"]
```

A simple **mass-balance** on a recycling stream shows why yield and
contamination matter:

```text
Recycling mass balance
    Collected PET bottles      = 1000 kg
    Sorting loss (labels, caps, wrong resin) = 12 percent
    Washing/processing loss    = 8 percent of what remains

    after sorting  = 1000 * (1 - 0.12) = 880 kg
    after washing  = 880  * (1 - 0.08) = 810 kg
    recycled pellet yield = 810 / 1000 = 81 percent
```

The lost 19 percent, plus chain shortening on each melt cycle, is why
mechanical recycling alone cannot fully close the loop - and why chemical
recycling and better design-for-recycling matter.

Remember: bio-based, biodegradable, and recyclable are distinct; judge the
real benefit with a life-cycle assessment, not the label alone.
