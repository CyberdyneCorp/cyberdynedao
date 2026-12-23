# Assembling the dataset: ChEMBL, PDB and beyond

Every model downstream is only as good as the data you assemble now. The core
public sources are **ChEMBL** (curated bioactivities — IC50, Ki, EC50 with
assay context), **PubChem** (bioassay screens), the **PDB** (3D protein and
complex structures), and **BindingDB** (binding affinities).

You pull all measured compounds for your target, then **harmonize** units:
activities are converted to a common log scale, $pIC_{50} = -\log_{10}(IC_{50})$
with $IC_{50}$ in molar, so that a wide dynamic range becomes a well-behaved
continuous label.

```mermaid
flowchart LR
  CHEMBL[ChEMBL bioactivities] --> Merge[Merge by target]
  PUBCHEM[PubChem assays] --> Merge
  BDB[BindingDB] --> Merge
  PDB[PDB structures] --> Merge
  Merge --> DS[Project dataset]
```

Because activity spans many orders of magnitude, the log transform also makes
the label distribution roughly symmetric, which most regressors prefer.

```plot
{"title": "Activity is log-distributed: convert IC50 to pIC50", "xLabel": "IC50 (uM)", "yLabel": "relative count", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "raw IC50 counts", "color": "#dc2626"}]}
```

**Next:** cleaning that data so the project does not inherit its errors.
