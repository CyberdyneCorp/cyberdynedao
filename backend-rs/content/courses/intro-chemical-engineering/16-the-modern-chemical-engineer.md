# The modern chemical engineer

The fundamentals do not change, but the **tools** have been transformed.
Today's chemical engineer works as much with **software, data and AI** as
with pumps and columns. This is the frontier the rest of your studies
prepare you for.

**Process simulation** is now universal. Instead of solving balances by
hand, engineers build a digital model of the whole plant in tools like
**Aspen Plus / HYSYS** or the open-source **DWSIM**, and ask "what if?"
before touching any steel. You specify feeds and equipment; the simulator
solves the mass and energy balances and thermodynamics for the entire
flowsheet.

Four shifts define the modern practice:

- **Machine learning for optimization** - plants generate oceans of sensor
  data. ML models learn to predict yield, energy use or product quality
  and then tune operating conditions in real time - often beating
  hand-tuned setpoints. **Soft sensors** infer hard-to-measure properties
  from easy ones.
- **Digital twins and Industry 4.0** - a live simulation mirrors the real
  plant, fed by its sensors, used to test changes, train operators and do
  **predictive maintenance** (fix a pump before it fails). This is the
  "smart plant" of Industry 4.0.
- **Molecular and drug discovery** - AI now accelerates the chemistry
  itself: **cheminformatics** and **QSAR** models predict properties from
  structure, **molecular docking** screens drug candidates, **generative
  models** invent new molecules, and **AlphaFold-style** models predict
  protein structures that once took years to determine.
- **ML property prediction** - fast surrogate models estimate physical
  properties, reaction rates and phase behaviour in a fraction of the time
  a rigorous simulation takes, so engineers can explore far more designs.

A tiny taste of the data-driven workflow, fitting a model that predicts
reactor yield from temperature and pressure:

```python
# fit a surrogate model of yield from process data
import numpy as np
from sklearn.linear_model import LinearRegression

# columns: temperature (deg C), pressure (bar)
X = np.array([[220, 28], [250, 30], [265, 30], [280, 32]])
y = np.array([0.71, 0.82, 0.85, 0.83])   # measured yield fraction

model = LinearRegression().fit(X, y)
print(model.predict([[260, 30]]))         # predicted yield at new setpoint
```

Underlying it all remains the same engineer's judgement: a model is only
as good as the physics and data behind it. AI is a powerful tool on top of
the fundamentals - not a replacement for them.

```mermaid
graph TD
    PLANT["Physical plant with sensors"] --> DATA["Process data"]
    DATA --> ML["Machine learning optimization"]
    DATA --> TWIN["Digital twin"]
    TWIN --> MAINT["Predictive maintenance"]
    ML --> CONTROL["Real time setpoint tuning"]
    SIM["Process simulation Aspen and DWSIM"] --> TWIN
    AICHEM["AI for molecules"] --> DISCOVERY["Drug and materials discovery"]
```

Remember: simulation, data and AI multiply what a chemical engineer can
do - but they sit on top of mass balances, thermodynamics and transport,
which is exactly why this course starts there.
