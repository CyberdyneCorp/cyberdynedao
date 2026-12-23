# BIM coordination of MEP systems

A modern building routes **MEP** - Mechanical (HVAC), Electrical, and
Plumbing (which includes all the water, sewage, storm and fire systems in
this course) - through the same tight ceiling and shaft space. **BIM
(Building Information Modeling)** coordinates them in a shared 3D model so
conflicts are found on screen, not on site.

Core practices:

- **Federated model** - each discipline authors its own model; they are
  combined ('federated') for coordination.
- **Clash detection** - software (e.g. Navisworks, Solibri) automatically
  finds where a **duct**, a **cable tray**, a **water pipe** and a
  **sprinkler line** occupy the same space (**hard clash**) or violate
  clearance/access rules (**soft clash**).
- **IFC** - the open **Industry Foundation Classes** exchange format lets
  models from different tools interoperate (openBIM).
- **LOD (Level of Development)** - how detailed/reliable an element is,
  from LOD 100 (concept) to LOD 400 (fabrication).

Coordinating early turns expensive on-site rework into a cheap model edit,
and the same model feeds quantities, fabrication and the **digital twin**
used to operate the building.

```mermaid
graph TD
    ARCH["Architecture model"] --> FED["Federated BIM model"]
    HVAC["Mechanical HVAC"] --> FED
    ELEC["Electrical"] --> FED
    PLUMB["Plumbing water sewage fire"] --> FED
    FED --> CLASH["Automated clash detection"]
    CLASH --> FIX["Resolve before construction"]
    FIX --> TWIN["Digital twin for operations"]
```

**Worked example - clash count and rework saving.**

```python
# Rough coordination benefit: cost avoided by fixing clashes in the model
clashes_found = 320          # hard + soft clashes in the federated model
avg_onsite_rework = 1500     # currency per clash if caught during build
model_fix_cost = 80          # currency per clash resolved in BIM

onsite_cost = clashes_found * avg_onsite_rework   # 480000
bim_cost = clashes_found * model_fix_cost         # 25600
savings = onsite_cost - bim_cost                  # 454400

print(f"Resolving {clashes_found} clashes in BIM saves {savings} vs site rework")
# Resolving 320 clashes in BIM saves 454400 vs site rework
```

Remember: MEP shares the same crowded space, so **federate the models,
clash-detect, and resolve on screen** - each conflict fixed in BIM is a
much cheaper problem than one discovered by a plumber on site.
