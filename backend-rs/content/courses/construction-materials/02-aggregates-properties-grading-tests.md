# Aggregates - properties, grading, tests

**Aggregates** are the granular materials - sand, gravel, crushed stone -
that make up roughly **70 percent of the volume** of concrete and mortar.
They are far cheaper than cement and, being inert and strong, they carry
much of the load. Good aggregate is not filler; it is structure.

We classify them by size:

- **Fine aggregate** (sand) - passes the 4.75 mm sieve (NBR NM 248 / ASTM
  C33). It fills the gaps between the coarse grains.
- **Coarse aggregate** (gravel, crushed stone) - retained on 4.75 mm. Its
  **maximum size** must suit the member and rebar spacing.

The key properties an engineer checks:

- **Grading (particle-size distribution)** - a well-graded mix has a
  smooth spread of sizes so small grains fill the voids between large
  ones. Less void means less paste needed, so a stronger, cheaper mix.
- **Fineness modulus (FM)** - a single number summarizing sand coarseness,
  from a standard sieve stack. Higher FM = coarser sand.
- **Specific gravity and water absorption** - needed to convert between
  mass and volume and to correct mix water for moisture the grains hold.
- **Cleanliness** - clay, silt and organic matter weaken the paste-to-
  aggregate bond; limits are set by standard.
- **Abrasion resistance** - the Los Angeles abrasion test (ASTM C131)
  measures wear, critical for road surface aggregate.

The **fineness modulus** is the sum of the cumulative percentages
retained on the standard sieves, divided by 100:

```text
Fineness Modulus (FM)
---------------------
FM = (sum of cumulative % retained on standard sieves) / 100

Standard sieves: 4.75, 2.36, 1.18, 0.60, 0.30, 0.15 mm

Worked example (cumulative % retained):
  4.75 mm .....  0
  2.36 mm ..... 12
  1.18 mm ..... 33
  0.60 mm ..... 57
  0.30 mm ..... 78
  0.15 mm ..... 95
  sum = 275   ->   FM = 275 / 100 = 2.75

FM about 2.3-3.1 is a typical medium sand for concrete.
```

```mermaid
graph TD
    SAMPLE["Aggregate sample"] --> SIEVE["Sieve analysis"]
    SIEVE --> FINE["Fine aggregate sand"]
    SIEVE --> COARSE["Coarse aggregate gravel"]
    FINE --> FM["Fineness modulus"]
    SIEVE --> GRADE["Grading curve"]
    GRADE --> WELL["Well graded low voids"]
    GRADE --> POOR["Poorly graded high voids"]
```

Remember: aggregate quality is decided by **grading, cleanliness and
strength** - measured with the sieve stack, absorption and abrasion tests
before a single batch of concrete is mixed.
