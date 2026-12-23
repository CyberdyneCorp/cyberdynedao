
# Database search & peptide-spectrum matches

Given an experimental MS2 spectrum, how do we name the peptide? **Database
search** engines (SEQUEST, Mascot, Andromeda in MaxQuant, MSFragger) take a
protein FASTA file, perform an *in silico* tryptic digest, predict the theoretical
fragment ions for each candidate peptide within the precursor mass tolerance, and
**score** the match against the observed spectrum.

```mermaid
flowchart LR
  A["Protein FASTA"] --> B["In silico digest -> candidate peptides"]
  C["Observed MS2"] --> D["Match to predicted fragments"]
  B --> D
  D --> E["Score each PSM"]
  E --> F["Best peptide-spectrum match"]
```

The output is a **peptide-spectrum match (PSM)** with a score reflecting how many
predicted b/y ions are observed and how intense they are. Engines like Andromeda
use a binomial probability that the observed matches arose by chance; lower
probability means a better, more significant match.

Key search parameters: **precursor tolerance** (e.g. 10 ppm on a high-res
instrument), **fragment tolerance**, **fixed modifications** (carbamidomethyl on
Cys from alkylation), **variable modifications** (oxidized Met), and **missed
cleavages**. Too loose a tolerance inflates the candidate list and false matches;
too tight loses real IDs. The score distribution of correct matches separates
from random ones — but never perfectly, which is why we need statistical control.

**Next:** controlling errors with target-decoy FDR.
