
# Geometric characteristics and feature control frames

ASME Y14.5 defines **14 geometric characteristics** in five families:

- **Form** (no datum): straightness, flatness, circularity, cylindricity.
- **Orientation**: parallelism, perpendicularity, angularity.
- **Location**: position, concentricity, symmetry.
- **Profile**: profile of a line, profile of a surface.
- **Runout**: circular runout, total runout.

Each control is written in a **feature control frame (FCF)**: a rectangle reading
left to right as *characteristic symbol | tolerance zone (with modifiers) |
datum references*. For example, position $\varnothing 0.2\,\text{(M)}$ to datums
A B C means "the axis must lie within a 0.2 mm cylindrical zone at MMC, oriented
and located by the A-B-C datum reference frame".

```mermaid
flowchart LR
  FCF["Feature Control Frame"] --> SYM["Symbol - e.g. position"]
  FCF --> TOL["Tolerance + modifier - 0.2 (M)"]
  FCF --> D["Datums - A | B | C (primary->tertiary)"]
  SYM --> FAM{"Family"}
  FAM --> FORM["Form"]
  FAM --> ORI["Orientation"]
  FAM --> LOC["Location"]
  FAM --> RUN["Runout / Profile"]
```

The tolerance value is the **diameter or width of the zone** within which the
controlled feature (axis, surface, center plane) must lie. Form controls take no
datum; orientation, location and runout require one or more.

```python
characteristics = {
    "form":        ["straightness", "flatness", "circularity", "cylindricity"],
    "orientation": ["parallelism", "perpendicularity", "angularity"],
    "location":    ["position", "concentricity", "symmetry"],
    "profile":     ["profile_of_line", "profile_of_surface"],
    "runout":      ["circular_runout", "total_runout"],
}
print(sum(len(v) for v in characteristics.values()))  # 14
```

**Next:** how datums build the reference frame that everything is measured against.
