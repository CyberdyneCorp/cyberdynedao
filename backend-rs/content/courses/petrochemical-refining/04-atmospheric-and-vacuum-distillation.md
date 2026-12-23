# Atmospheric and vacuum distillation

Distillation is the refinery's first and largest separation. It exploits
one fact: different hydrocarbons **boil at different temperatures**.
Heated crude is separated into fractions by boiling range in a tall
**fractionating column** with dozens of trays.

The **Crude Distillation Unit (CDU)** runs near atmospheric pressure.
Crude is preheated against hot products, then fired to about 350-380
degrees Celsius in a furnace and flashed into the column. Light molecules
rise and condense high on cooler trays; heavy molecules stay low. Typical
cuts, lightest to heaviest:

```text
Product cut          Boiling range        Approx yield (light crude)
-------------------  -------------------  --------------------------
Fuel gas + LPG       below 30 C            2-4 vol percent
Light naphtha        30-90 C               6-10 vol percent
Heavy naphtha        90-180 C              12-18 vol percent
Kerosene / jet       180-260 C            10-15 vol percent
Atmospheric gas oil  260-350 C            15-22 vol percent
Atmospheric residue  above 350 C          35-50 vol percent
```

The **atmospheric residue** still holds valuable gas oil, but heating it
hotter at atmospheric pressure would **thermally crack** (coke) the
molecules. The solution is the **Vacuum Distillation Unit (VDU)**: lower
the pressure to roughly 10-40 mmHg absolute, which lowers boiling points,
so heavy gas oils vaporize at furnace temperatures that avoid cracking.

Vacuum splits the residue into **Vacuum Gas Oil (VGO)** - feed for the
cracker - and **Vacuum Residue**, the heaviest bottoms for coking,
asphalt or heavy fuel oil.

```mermaid
graph TD
    CRUDE["Desalted crude"] --> FURN["Furnace heat"]
    FURN --> CDU["Atmospheric column"]
    CDU --> NAP["Naphtha"]
    CDU --> KERO["Kerosene and jet"]
    CDU --> AGO["Atmospheric gas oil"]
    CDU --> ATR["Atmospheric residue"]
    ATR --> VDU["Vacuum column low pressure"]
    VDU --> VGO["Vacuum gas oil to cracker"]
    VDU --> VR["Vacuum residue"]
```

Remember: the CDU makes the first cut at atmospheric pressure; the VDU
recovers more distillate from the residue by lowering the pressure so
heavy molecules boil below their cracking temperature.
