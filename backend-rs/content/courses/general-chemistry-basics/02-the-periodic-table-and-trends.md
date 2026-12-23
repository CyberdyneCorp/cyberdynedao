
# The periodic table and trends

Arranged by increasing $Z$, the periodic table groups elements with similar
**valence electron configurations** into vertical **groups** and horizontal
**periods**. The structure mirrors orbital filling: s-block (groups 1–2),
p-block (13–18), d-block (transition metals) and f-block (lanthanides/actinides).

```mermaid
flowchart LR
  PT["Periodic table"] --> S["s-block: alkali, alkaline earth"]
  PT --> P["p-block: nonmetals, halogens, noble gases"]
  PT --> D["d-block: transition metals"]
  PT --> F["f-block: lanthanides, actinides"]
```

Three trends explain most reactivity:

- **Atomic radius** *decreases* across a period (rising nuclear charge pulls
  electrons in) and *increases* down a group (more shells).
- **Ionisation energy** — the energy to remove an electron — *increases*
  across, *decreases* down.
- **Electronegativity** (Pauling scale) measures pull on bonding electrons:
  fluorine is highest (3.98), francium lowest.

Effective nuclear charge $Z_{eff} = Z - S$ (with screening $S$) drives the
across-period rise:

```plot
{"title": "Ionisation energy rising with effective nuclear charge", "xLabel": "Z_eff", "yLabel": "relative ionisation energy", "xRange": [1, 8], "yRange": [0, 9], "grid": true, "functions": [{"expr": "x", "label": "~ Z_eff", "color": "#dc2626"}]}
```

Noble gases sit at the right with full shells — chemically inert — explaining why
other atoms react to reach such stable configurations.

**Next:** the bonds atoms form to gain stability.
