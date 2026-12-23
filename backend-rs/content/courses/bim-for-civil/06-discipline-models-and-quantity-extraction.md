# Discipline models and quantity extraction

On a real project each discipline authors its **own model** - structures,
architecture, MEP, drainage, earthworks, roads - to a shared coordinate
system and standard. These are combined into a **federated model** for
coordination, but stay separately owned so each team controls its own
data. The **BIM Execution Plan (BEP)** records who owns what, the modeling
standards, LOD and exchange formats.

Because every object carries quantities, **takeoff** (quantity extraction)
becomes a query over the model rather than manual counting from drawings -
faster and far less error-prone. This is the heart of **5D** costing.

A quantity schedule pulled from a structural model looks like this - each
row is computed from the objects, not typed by hand:

```text
Bill item      Element type          Count   Qty       Unit
---------------------------------------------------------------
03-31-00       Bored pile D800        42      756.0    m
03-30-00       Pile cap C30/37        14       98.5    m3
03-30-00       Ground beam            26      141.2    m3
05-12-00       Steel girder S355      12       88.4    t
03-30-00       Deck slab C35/45        1      312.0    m3
```

Two cautions keep takeoff trustworthy:

- **Model to a consistent method of measurement** - agree units and rules
  (for example NBR 12721 or a standard method of measurement) so quantities
  map cleanly to bill items.
- **Classify every object** - attach a classification code (Uniclass,
  OmniClass or a project cost code) so quantities aggregate correctly.

```mermaid
graph TD
    STRUCT["Structures model"] --> FED["Federated model"]
    ARCH["Architecture model"] --> FED
    DRAIN["Drainage model"] --> FED
    EARTH["Earthworks model"] --> FED
    FED --> QTO["Quantity takeoff query"]
    QTO --> BOQ["Bill of quantities"]
```

Remember: separate ownership, federated view. Because objects carry
quantities and classification, the bill of quantities is generated from
the model - keep the classification clean and it stays reliable.
