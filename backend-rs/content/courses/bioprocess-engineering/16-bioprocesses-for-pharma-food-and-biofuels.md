# Bioprocesses for pharma, food and biofuels

The same toolkit - a healthy organism, a controlled reactor, oxygen
transfer, sterility and downstream purification - serves very different
industries, each with its own priorities.

**Pharmaceutical bioprocessing** makes antibiotics, vaccines, and
**biologics** (therapeutic proteins and monoclonal antibodies, often from
CHO cells). Here **purity, safety and consistency** dominate. Production
runs under **GMP** (Good Manufacturing Practice) with validated steps,
extensive documentation, and quality built in by design - the modern
**QbD (Quality by Design)** and **PAT (Process Analytical Technology)**
approaches follow **ICH** guidelines. Value per gram is high, so complex
multi-step DSP is justified.

**Food and beverage bioprocessing** is the oldest: **brewing and wine**
(yeast fermenting sugar to ethanol and CO2), **baking**, **dairy** (lactic
acid bacteria for yoghurt and cheese), and food ingredients (citric acid,
amino acids like glutamate, enzymes, single-cell protein). Priorities are
**flavor, safety, food-grade materials and cost**.

**Biofuels** turn biomass into energy carriers: **bioethanol** (yeast
fermenting sugars from corn or sugarcane; **cellulosic** ethanol from
pretreated and enzyme-hydrolyzed plant fibre), **biodiesel**
(transesterification of oils, sometimes enzyme-catalyzed), and **biogas**
(anaerobic digestion to methane). Here the product is cheap, so
**feedstock cost, yield and energy balance** decide viability.

The **stoichiometry** of ethanol fermentation is a useful anchor:

```text
Alcoholic fermentation (Gay-Lussac):

  C6H12O6  ->  2 C2H5OH  +  2 CO2
  glucose      ethanol       carbon dioxide

Mass basis (molar masses g/mol):
  glucose 180,  ethanol 2 x 46 = 92,  CO2 2 x 44 = 88

Theoretical yield of ethanol:
  92 / 180 = 0.511 g ethanol per g glucose

Real yields reach about 90 to 93 percent of this because some sugar goes
to yeast biomass and byproducts. From 1000 kg glucose:
  ideal  = 511 kg ethanol;  at 92 percent = 470 kg ethanol.
```

```mermaid
graph TD
    ORG["Organism and reactor"] --> PHARMA["Pharma GMP biologics"]
    ORG --> FOOD["Food brewing dairy"]
    ORG --> FUEL["Biofuels ethanol biogas"]
    PHARMA --> PURITY["Purity and safety"]
    FOOD --> FLAVOR["Flavor and cost"]
    FUEL --> ENERGY["Feedstock and energy balance"]
```

Remember: one bioprocess toolkit, three worlds - pharma optimizes for
purity and GMP compliance, food for flavor, safety and cost, biofuels for
feedstock cost and energy balance.
