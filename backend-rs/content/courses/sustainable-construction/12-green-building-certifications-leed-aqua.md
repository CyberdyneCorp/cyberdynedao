# Green building certifications (LEED, AQUA)

**Green building certifications** are third-party rating systems that turn
"sustainable" from a claim into a **verified, comparable score**. They set
credit categories, award points for meeting them, and certify the building
at a level. The main schemes an engineer meets are **LEED** (US Green
Building Council, global), **BREEAM** (UK, Europe), and **AQUA-HQE** - the
Brazilian adaptation of the French **HQE** standard, run by Fundacao Vanzolini.

**LEED** awards points across categories - Location and Transport,
Sustainable Sites, Water Efficiency, **Energy and Atmosphere** (the largest
weighting), Materials and Resources, Indoor Environmental Quality, and
Innovation. The total maps to a **certification level**:

```text
LEED certification thresholds (100 base points):
  Certified   40 - 49 points
  Silver      50 - 59 points
  Gold        60 - 79 points
  Platinum    80+  points
```

**AQUA-HQE** organizes performance into **14 categories** grouped under
site, construction, management, and comfort/health, each rated Good,
Superior, or Excellent, and audited at each phase of the project (program,
design, and construction). It is tailored to the Brazilian climate and
regulatory context (aligned with **ABNT NBR 15575** performance
requirements).

The value of certification: it forces **integrated design** early, gives
clients and markets a trusted label, and makes performance measurable. The
risk: chasing points ("greenwashing by checklist") instead of real
outcomes - the score is a means, not the goal.

```mermaid
graph TD
    CATS["Credit categories"] --> ENERGY["Energy and atmosphere"]
    CATS --> WATER["Water efficiency"]
    CATS --> MAT["Materials and resources"]
    CATS --> IEQ["Indoor environmental quality"]
    ENERGY --> POINTS["Award points"]
    WATER --> POINTS
    MAT --> POINTS
    IEQ --> POINTS
    POINTS --> LEVEL["Certification level"]
```

A worked **LEED level** determination:

```text
Points earned by category:
  Location and Transport        =  12
  Sustainable Sites             =   8
  Water Efficiency              =   9
  Energy and Atmosphere         =  24
  Materials and Resources       =   8
  Indoor Environmental Quality  =   4
  Innovation and Regional       =   2
  ------------------------------------
  Total                         =  67 points

67 points falls in the 60 to 79 band  ->  LEED Gold.
```

Remember: certifications verify and compare sustainability, but the points
are a proxy - design for the real outcome and let the rating follow.
