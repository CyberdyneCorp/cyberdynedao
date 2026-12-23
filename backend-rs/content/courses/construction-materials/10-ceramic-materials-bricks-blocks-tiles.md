# Ceramic materials - bricks, blocks, tiles

**Ceramics** are made by shaping clay and **firing** it at high
temperature. Firing drives off water and **sinters** the clay grains into
a hard, durable, fire-resistant body. The family covers structural units
(bricks and hollow blocks) and finishes (floor and wall tiles).

The main products:

- **Solid and perforated bricks** - the classic small unit, laid in
  mortar. Perforations lighten them and improve insulation.
- **Hollow ceramic blocks (tijolo/bloco)** - large voided units for fast
  masonry; the sealing block (bloco de vedacao) is non-structural, the
  structural block (bloco estrutural) carries load.
- **Tiles (ceramic and porcelain)** - fired finishes; porcelain tile is
  fired hotter and denser, so it absorbs far less water.

The properties that decide fitness for use:

- **Compressive strength** - governs structural masonry; a sealing block
  needs less than a load-bearing one (NBR 15270 sets minimums).
- **Water absorption** - a **durability and frost indicator**; a body that
  drinks too much water is weaker and spalls in freeze-thaw. It is the
  headline property for classifying **tiles**.
- **Dimensional accuracy and warping** - matters for laying and joint
  width.
- **Abrasion (PEI) rating** - for floor tiles, resistance to foot traffic
  wear.

**Water absorption** classifies tiles into groups (ISO 13006 / NBR 13818):

```text
Water absorption test (boiling method)
--------------------------------------
Absorption (%) = ((wet mass - dry mass) / dry mass) x 100

  dry mass  (oven dried) ..... 2000 g
  wet mass  (after boil) ..... 2060 g
  absorption = (2060 - 2000) / 2000 x 100 = 3.0 %

Tile groups by absorption:
  BIa   <= 0.5 %   porcelain - very dense, exterior, wet areas
  BIb   0.5 - 3 %  low absorption
  BIIa  3 - 6 %    medium
  BIII  > 10 %     high - interior wall tile only
```

```mermaid
graph TD
    CLAY["Clay shaped and dried"] --> FIRE["Fired and sintered"]
    FIRE --> BRICK["Bricks and blocks"]
    FIRE --> TILE["Tiles"]
    BRICK --> STRENGTH["Compressive strength governs"]
    TILE --> ABS["Water absorption governs"]
    ABS --> PORC["Low absorption porcelain durable"]
    ABS --> WALL["High absorption interior only"]
```

Remember: for **structural ceramics** the governing property is
**compressive strength**; for **tiles** it is **water absorption** - the
denser the fired body, the more durable and weather-resistant it is.
