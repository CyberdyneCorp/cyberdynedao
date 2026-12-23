# Wastewater treatment processes

The **ETE** (Estacao de Tratamento de Esgoto) removes pollutants from sewage
before returning the water to a river or the sea. Treatment is organized in
**levels**, each targeting a coarser-to-finer class of pollutant:

- **Preliminary** - physical removal of coarse solids and grit. **Bar
  screens** catch rags and debris; **grit chambers** let sand settle. Protects
  downstream pumps and pipes.
- **Primary** - **sedimentation** in quiescent tanks lets settleable organic
  solids fall out as raw sludge and floatables be skimmed. Removes roughly
  25 to 40% of the **BOD**.
- **Secondary** - **biological** treatment: microorganisms consume the
  dissolved and colloidal organic matter. Common processes are **activated
  sludge** (aerated tank plus a secondary clarifier) and **anaerobic reactors**
  such as the **UASB**, widely used in Brazil for warm climates. Removes 85 to
  95% of BOD overall.
- **Tertiary/advanced** - polishing for specific targets: **nutrient removal**
  (nitrogen and phosphorus, to prevent eutrophication), filtration, and
  **disinfection** (chlorine, UV, or ozone) to kill pathogens before
  discharge.

The master pollutant indicator is **BOD** (Biochemical Oxygen Demand): the
oxygen microbes need to break down the organic load. Raw domestic sewage is
around 300 mg/L BOD; Brazilian discharge standards (CONAMA 430) require either
a maximum of 120 mg/L or at least 60% removal, and states often demand more.

```mermaid
graph LR
    RAW["Raw sewage"] --> PRE["Preliminary screens and grit"]
    PRE --> PRIM["Primary sedimentation"]
    PRIM --> SEC["Secondary biological"]
    SEC --> TERT["Tertiary nutrients and disinfection"]
    TERT --> OUT["Treated effluent to river"]
    PRIM --> SL["Sludge stream"]
    SEC --> SL
```

**Worked example - required removal efficiency.** Influent BOD = 320 mg/L. The
river-discharge limit is 30 mg/L (a stricter state standard).

```text
Overall efficiency needed:
  E = (BOD.in - BOD.out) / BOD.in
    = (320 - 30) / 320
    = 290 / 320
    = 0.906  ->  90.6% removal.

Primary alone (~35%) leaves 320 * (1 - 0.35) = 208 mg/L  -> not enough.
Add secondary activated sludge (~90% of what enters it):
  208 * (1 - 0.90) = 20.8 mg/L  -> below 30 mg/L, target met.
```

Remember: treatment is staged by pollutant size and type - physical, then
settling, then biological, then polishing - and you size each stage to hit
the required **BOD** (and nutrient) removal for the receiving water.
