
# Mutation and horizontal gene transfer

Genetic variation arises by **mutation** and is shuffled by **recombination**.
Point mutations (substitutions, frameshifts) occur spontaneously from
replication errors and damage; the **mutation rate** is roughly constant per
base per replication, so mutants accumulate in proportion to population size and
generations.

```mermaid
flowchart TB
  HGT["Horizontal gene transfer"] --> TRANS["Transformation: free DNA uptake"]
  HGT --> TDUCT["Transduction: phage-mediated"]
  HGT --> CONJ["Conjugation: plasmid via pilus"]
```

What makes bacteria evolve fast is **horizontal gene transfer (HGT)** — moving
DNA between cells, even across species:

- **Transformation**: competent cells take up free environmental DNA.
- **Transduction**: a bacteriophage accidentally packages and delivers host DNA.
- **Conjugation**: a donor transfers a plasmid (e.g. the F plasmid) through a
  pilus-mediated mating bridge.

HGT spreads antibiotic-resistance and virulence genes rapidly. The expected
number of resistant mutants in a culture scales with population size; on a log
scale the count of pre-existing resistant cells rises with the total cells
screened:

```plot
{"title": "Expected resistant mutants vs population size", "xLabel": "population size (relative)", "yLabel": "resistant cells (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "0.9*x", "label": "mutants ~ mutation rate x N", "color": "#2563eb"}]}
```

The **Luria-Delbruck** fluctuation test showed such mutations arise *before*
selection, not in response to it — a landmark for Darwinian evolution in
microbes.

**Next:** how we kill microbes.
