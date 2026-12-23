# Drying

**Drying** removes a liquid (usually water) from a **solid** by
vaporizing it, typically with warm air. It is the last step for many
products - pharmaceuticals, food powders, polymers - and it controls final
moisture, particle properties and stability.

The heart of drying is the **drying-rate curve**, which has two regimes:

- **Constant-rate period** - the surface stays wet, water evaporates as if
  from a free liquid, and the rate is set by **heat and mass transfer**
  from the air (air temperature, humidity and velocity). Removing more air
  or hotter air speeds it up.
- **Falling-rate period** - once the surface dries, moisture must diffuse
  from inside the solid to the surface. The rate drops and is controlled
  by the **material**, not the air. This is where most of the time goes.

The target is the **equilibrium moisture content**: a solid in contact
with air of a given humidity can only be dried down to the moisture in
balance with that air - you cannot go below it without drier air.

A worked drying-time estimate for the constant-rate period:

```text
Wet solid: 100 kg dry basis, from X1 = 0.40 to Xc = 0.15 kg water/kg dry
Water to remove in constant-rate period:
  W = 100 * (0.40 - 0.15) = 25 kg

Exposed area A = 5 m2, constant drying rate Rc = 1.5 kg/(m2 h)
  Rate of removal = Rc * A = 1.5 * 5 = 7.5 kg/h

Constant-rate drying time:
  t = W / (Rc * A) = 25 / 7.5 = 3.3 h

The falling-rate period below Xc is slower and is integrated separately
from the falling-rate curve down to the target moisture.
```

Equipment matches the material: **tray** dryers for batches, **rotary**
and **fluidized-bed** dryers for free-flowing solids, **spray** dryers to
turn a liquid feed directly into a powder.

```mermaid
graph LR
    WET["Wet solid feed"] --> HEAT["Warm air supplies heat"]
    HEAT --> CONST["Constant rate surface wet"]
    CONST --> CRIT["Critical moisture content"]
    CRIT --> FALL["Falling rate internal diffusion"]
    FALL --> EQ["Equilibrium moisture reached"]
    EQ --> DRY["Dry product"]
```

Remember: drying has a fast constant-rate period set by the air and a slow
falling-rate period set by the solid, and you can only reach the
equilibrium moisture in balance with the drying air.
