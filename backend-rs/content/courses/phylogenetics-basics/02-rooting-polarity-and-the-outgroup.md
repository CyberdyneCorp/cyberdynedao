
# Rooting, polarity and the outgroup

An **unrooted tree** shows relationships but not the *direction* of time: it has no
identified oldest ancestor. **Rooting** places the root and so gives **polarity** —
which character states are ancestral (**plesiomorphic**) versus derived
(**apomorphic**). Only a rooted tree lets us speak of "ancestor" and "descendant".

The standard method is the **outgroup**: include one or more taxa known to lie
*outside* the group of interest (the **ingroup**). The root is placed on the branch
connecting outgroup to ingroup. A good outgroup is closely related enough to align,
but unambiguously outside the ingroup.

```mermaid
flowchart LR
  OUT["Outgroup (e.g. lamprey)"] --> ROOT["Root"]
  ROOT --> ING["Ingroup MRCA"]
  ING --> SP1["fish"]
  ING --> SP2["tetrapods"]
```

Two outgroup-free alternatives exist. **Midpoint rooting** places the root at the
midpoint of the longest tip-to-tip path, assuming a roughly constant rate (a
**molecular clock**). The **molecular-clock / least-squares** rooting fits a clock
explicitly. Both can mislead when rates vary across lineages, so an outgroup is
preferred whenever a suitable one exists.

**Next:** homology — the basis for comparing sequences at all.
