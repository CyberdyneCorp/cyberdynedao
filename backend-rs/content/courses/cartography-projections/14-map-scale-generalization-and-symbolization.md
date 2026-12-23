# Map scale, generalization and symbolization

Beyond projections, a *readable* map depends on three ideas: scale,
generalization, and symbolization.

**Scale** is the ratio of map distance to ground distance, written as a
**representative fraction** like 1:25,000 - one unit on the map equals
25,000 on the ground. Note the wording:

- A **large-scale** map (1:1,000) covers a **small area** in **great
  detail** - a city block, a site plan.
- A **small-scale** map (1:10,000,000) covers a **large area** with
  **little detail** - a whole continent.

The fraction is larger (1/1,000 > 1/10,000,000) for the large-scale map -
that is the source of the everyday confusion.

**Generalization** is simplifying reality to fit the scale. You cannot
draw every bend of a coastline on a world map, so you **simplify**
geometry, **select** what to keep, **aggregate** small features, and
**displace** symbols that would collide. The **Douglas-Peucker** algorithm
is the classic line-simplification method.

**Symbolization** turns data into visual marks using the **visual
variables** - position, size, shape, colour hue, colour value, and pattern
- so a reader decodes the map at a glance. Sequential data (population
density) maps to a light-to-dark **colour value** ramp; categorical data
(land-use type) maps to distinct **hues**.

```text
Scale rule of thumb (representative fraction):
    1:1 000          large scale,  small area,  high detail
    1:25 000         topographic map
    1:10 000 000     small scale,  large area,  low detail

Ground distance from map distance:
    map length x scale denominator = ground length
    4 cm on a 1:25 000 map = 4 cm x 25 000 = 100 000 cm = 1.0 km
```

```mermaid
graph TD
    DATA["Geographic data"] --> SCALE["Choose scale ratio"]
    SCALE --> GEN["Generalize simplify select aggregate"]
    GEN --> SYM["Symbolize visual variables"]
    SYM --> HUE["Hue for categories"]
    SYM --> VALUE["Value ramp for quantities"]
    HUE --> MAP["Readable map"]
    VALUE --> MAP
```

Remember: large scale means small area and fine detail (the fraction is
larger); generalization simplifies to fit the scale; symbolization uses
visual variables - hue for categories, value for quantities - to make the
map legible.
