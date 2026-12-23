
# Spectroscopy and computational chemistry

Modern inorganic chemistry is driven by **spectroscopy** and **computation**.
Spectroscopic methods probe structure across the electromagnetic spectrum:

```mermaid
flowchart LR
  EM["electromagnetic probe"] --> UV["UV-Vis: d-d, charge-transfer"]
  EM --> IR["IR/Raman: vibrations, ligand modes"]
  EM --> NMR["NMR: nuclei environment"]
  EM --> EPR["EPR: unpaired electrons"]
  EM --> XAS["X-ray (XAS, XRD): oxidation state, geometry"]
```

The **Beer–Lambert law** $A = \varepsilon\,c\,\ell$ makes UV-Vis quantitative:
absorbance rises linearly with concentration, the basis of analytical assays:

```plot
{"title": "Beer-Lambert law: absorbance vs concentration", "xLabel": "concentration c (mM)", "yLabel": "absorbance A", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "0.9*x", "label": "A = epsilon c l", "color": "#16a34a"}]}
```

**Computational chemistry** predicts structure, energetics and spectra from first
principles. **Density functional theory (DFT)** solves the electronic structure
approximately, now standard for reaction mechanisms, $\Delta_o$ splittings and
redox potentials. Tools include Gaussian, ORCA, VASP and Quantum ESPRESSO.

**AI/machine learning** has transformed materials discovery: **machine-learning
interatomic potentials** (e.g. graph neural networks such as those behind
GNoME/MACE) approach DFT accuracy at orders-of-magnitude lower cost, enabling
high-throughput screening of catalysts and battery materials. Inverse-design and
generative models propose novel stable compounds, closing the loop with
autonomous, robot-run experimental laboratories.

**Next:** test the research-grade material.
