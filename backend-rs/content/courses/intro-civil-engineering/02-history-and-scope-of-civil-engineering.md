# History and scope of civil engineering

The word **civil** originally meant "not military": it named the
engineers who built for public and civilian life - aqueducts, roads,
harbours - as opposed to fortifications and war machines. That split, in
18th-century Europe, is where the modern profession got its name.

The practice is far older than the name. Roman **aqueducts** and roads,
Egyptian and Mesopotamian irrigation, medieval **cathedrals** and their
arches and flying buttresses - all are civil engineering solving the same
enduring problem: **carry loads safely, move water and people, and make
it last**. The 19th and 20th centuries added steel, reinforced concrete
and soil mechanics, turning craft rules of thumb into a quantitative
science.

Today the **scope** is broad. A useful way to see it is by the systems a
society needs:

- **Buildings** - housing, schools, hospitals, industry.
- **Transport** - roads, railways, bridges, airports, ports.
- **Water** - supply, drainage, sewage, dams, irrigation.
- **Energy and industry** - foundations for plants, offshore structures.
- **Environment** - flood defence, waste, land reclamation.

What unites them is a **method**: understand the demand (the loads and
flows), choose materials and a form, check it against the physics and the
codes, build it, and keep it serving. A quick sense of scale, comparing
the material strengths a civil engineer works with every day:

```text
Typical characteristic strengths (order of magnitude)
--------------------------------------------------------------
Material              Compression        Tension
--------------------------------------------------------------
Structural concrete   20 to 50 MPa       weak - reinforce it
Reinforcing steel     ~500 MPa           ~500 MPa (yield)
Structural timber      20 to 40 MPa      ~20 MPa
Soil (bearing)        0.1 to 0.6 MPa     essentially none
--------------------------------------------------------------
Lesson: concrete carries compression, steel carries tension,
and together (reinforced concrete) they do both.
```

```mermaid
graph TD
    NEED["Society needs infrastructure"] --> BUILD["Buildings"]
    NEED --> TRANS["Transport networks"]
    NEED --> WATER["Water and sanitation"]
    NEED --> ENERGY["Energy and industry"]
    NEED --> ENV["Environment and defence"]
    BUILD --> METHOD["Same method design to maintenance"]
    TRANS --> METHOD
    WATER --> METHOD
    ENERGY --> METHOD
    ENV --> METHOD
```

Remember: civil engineering is an ancient craft turned quantitative
science, and its scope is nothing less than the physical systems a
society runs on.
