# Quantity take-off and cost composition

The budget starts from **quantities**. **Quantity take-off** (or
*levantamento de quantitativos*) is the systematic measurement of every
item of work from the drawings and specifications - cubic metres of
concrete, square metres of formwork, kilograms of rebar, and so on -
following measurement conventions so nothing is missed or double counted.

Each quantity is then priced through a **unit-price composition**
(*composicao de custo unitario*, the basis of reference systems like
**SINAPI** and **TCPO**). A composition builds the cost of **one unit** of
a service from its **inputs**: labour, materials and equipment, each as a
**coefficient** (consumption per unit) times a **unit price**.

```text
Unit-price composition - 1 m3 of structural concrete (cast in place)

Input              Coefficient   Unit price     Cost per m3
Concrete C25        1.03 m3       105.00         108.15
Carpenter          0.80 h          22.00          17.60
Labourer           1.60 h          16.00          25.60
Concrete vibrator  0.30 h           8.00           2.40
                                   -------------------------
Direct unit cost per m3                          153.75
```

Multiply the composition's unit cost by the taken-off quantity to get the
**direct cost** of that service, and sum all services for the **total
direct cost** of the project:

```text
Service direct cost = unit cost * quantity

Concrete:   153.75 * 240 m3   =  36 900.00
Formwork:    62.00 * 1 850 m2  = 114 700.00
Rebar:        9.80 * 19 200 kg = 188 160.00
                                 -----------
Total direct cost (extract)      339 760.00
```

The coefficients embed **productivity and losses** - the 1.03 on concrete,
for instance, accounts for a 3 percent placing loss. Getting coefficients
right (from reference tables or your own historical data) is what makes an
estimate realistic.

```mermaid
graph TD
    DWG["Drawings and specs"] --> TO["Quantity take-off"]
    TO --> QTY["Quantities per service"]
    COMP["Unit-price composition"] --> UC["Unit cost of service"]
    QTY --> MULT["Quantity times unit cost"]
    UC --> MULT
    MULT --> DIRECT["Total direct cost"]
```

Remember: quantities from the drawings, unit costs from compositions,
multiply and sum for the **direct cost**. This is the raw cost of the work
itself - what it takes to convert it into a bid price is the next lesson.
