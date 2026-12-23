# Petrochemical building blocks (olefins and aromatics)

Fuels are most of the barrel by volume, but the highest-value molecules
often leave the refinery as **petrochemical feedstocks**. Almost the
entire chemical industry is built from a handful of building blocks in
two families.

**Olefins** are unsaturated molecules with a reactive carbon-carbon
double bond - **ethylene**, **propylene** and the **C4** olefins
(butadiene, butylenes). Their reactivity makes them the starting point
for polymers. The dominant source is the **steam cracker**: a hydrocarbon
feed (ethane, propane, or naphtha) is mixed with steam and heated to
about 800-850 degrees Celsius for a fraction of a second, then quenched.
Lighter feed favors ethylene; naphtha gives a broader olefin slate.

```text
Steam cracking of ethane to ethylene:

  C2H6   ->   C2H4  +  H2     (highly endothermic, very short residence time)

Ethylene chain:  ethylene -> polyethylene, ethylene oxide, ethylene glycol,
                              vinyl chloride -> PVC, styrene
```

**Aromatics** are the **BTX** group - **benzene, toluene, xylenes** -
recovered mainly from reformate and from steam-cracker pyrolysis
gasoline. They lead to another huge slice of the chemical world:

```text
Aromatic chains:
  benzene   -> styrene, phenol, cyclohexane -> nylon
  para-xylene -> terephthalic acid -> PET polyester (bottles, fiber)
  toluene   -> solvents, or disproportionation back to benzene + xylenes
```

The link back to refining is direct: the reformer that makes octane also
makes BTX, and the FCC and steam cracker make the olefins. A refinery
integrated with a petrochemical complex can shift molecules to whichever
market pays more.

```mermaid
graph TD
    FEED["Ethane propane or naphtha"] --> SC["Steam cracker"]
    SC --> ETH["Ethylene"]
    SC --> PROP["Propylene"]
    SC --> C4["C4 olefins and butadiene"]
    ETH --> PE["Polyethylene and derivatives"]
    PROP --> PP["Polypropylene and derivatives"]
    REF["Reformate and pygas"] --> BTX["Benzene toluene xylenes"]
    BTX --> POLY["Styrene nylon and PET polyester"]
```

Remember: olefins (ethylene, propylene, C4s) from steam cracking and
aromatics (BTX) from reforming are the two building-block families that
feed nearly all plastics, fibers and solvents. The same units that make
fuel quality also make these feedstocks.
