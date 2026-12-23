# The safety and sustainability mindset

In chemical engineering, **safety and sustainability come first** - before
yield, before cost. Processes handle flammable, toxic and high-pressure
materials, and history is full of tragedies (Flixborough, Bhopal, Texas
City) that reshaped the profession. A good engineer treats hazard as a
design input, not an afterthought.

The most important principle is the **hierarchy of controls** - the order
in which you should address a hazard:

1. **Inherently safer design** - remove the hazard at the source. Use less
   hazardous material, hold a smaller inventory, run at milder conditions.
   The best-known slogan: *"what you do not have cannot leak."*
2. **Engineering controls** - if a hazard must exist, contain it: relief
   valves, interlocks, containment, ventilation.
3. **Administrative controls** - procedures, training, permits, alarms.
4. **Personal protective equipment (PPE)** - the last line, not the first.

Structured methods make hazards visible before they bite. **HAZOP**
(Hazard and Operability study) walks through a process asking "what if"
with guidewords (no flow, more pressure, less temperature) at every point.
**Layers of protection** (LOPA) then check that enough independent
safeguards exist.

Alongside safety, **sustainability** is now a core objective, guided by
the **twelve principles of green chemistry** and **green engineering**:
prevent waste rather than treat it, maximize **atom economy**, use safer
solvents, and design for energy efficiency. A key metric is the **E-factor**:

```text
E-factor = mass of waste / mass of product

Bulk chemicals   E-factor ~ 1 to 5
Pharmaceuticals  E-factor ~ 25 to 100+  (lots of solvent and steps)

Lower is greener. Process intensification and better catalysis cut it.
```

```mermaid
graph TD
    HAZARD["Hazard identified"] --> INH["Inherently safer design"]
    INH --> ENG["Engineering controls"]
    ENG --> ADMIN["Administrative controls"]
    ADMIN --> PPE["Personal protective equipment"]
    INH --> GREEN["Green principles prevent waste"]
    GREEN --> EFACT["Low E factor"]
```

Remember: address hazards at the source first and treat waste as a design
failure. The safest, greenest plant is the one that never needed the
hazard or the waste in the first place.
