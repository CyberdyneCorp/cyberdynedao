
# Amino acids and the peptide bond

Proteins are polymers of **amino acids**, of which 20 are genetically encoded.
Each has a central $\alpha$-carbon bonded to an amino group, a carboxyl group, a
hydrogen, and a distinctive **side chain (R group)**. The side chains sort amino
acids into families — nonpolar, polar, acidic and basic — and those chemistries
determine how a protein folds and functions.

At physiological pH amino acids are **zwitterions**: the amino group is
protonated ($\mathrm{-NH_3^+}$) and the carboxyl deprotonated
($\mathrm{-COO^-}$). The pH at which net charge is zero is the **isoelectric
point (pI)**, the basis of separation by isoelectric focusing.

Amino acids link through the **peptide bond**, an amide formed by condensation
between one carboxyl and the next amino group. The peptide bond is **planar and
partially double-bonded** (resonance), restricting backbone rotation to the
$\phi$ and $\psi$ dihedral angles — the degrees of freedom mapped by a
Ramachandran plot.

```mermaid
flowchart LR
  AA1["Amino acid (–COOH)"] -->|"condensation, –H2O"| PB["Peptide bond (planar amide)"]
  AA2["Amino acid (–NH2)"] --> PB
  PB --> POLY["Polypeptide chain"]
  POLY --> FOLD["Folds into functional protein"]
```

Side-chain titration shapes a protein's charge across pH; a single ionisable
group follows the familiar sigmoidal curve around its pKa:

```plot
{"title": "Side-chain ionisation vs pH", "xLabel": "pH", "yLabel": "fraction charged", "xRange": [1, 9], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "fraction ionised", "color": "#16a34a"}]}
```

**Next:** test your grasp of the molecular foundations.
