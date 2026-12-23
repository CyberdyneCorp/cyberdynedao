# Sensitivity and risk analysis

Every number in an economic study is an estimate, and the NPV can flip
from positive to negative on assumptions you are not sure of. **Sensitivity
and risk analysis** ask: how wrong could we be, and which inputs matter
most?

**Sensitivity analysis** varies one input at a time and watches the
output. Plot NPV against each input across a range (say plus or minus 20
percent) and the steepest lines are the variables that dominate - a
**tornado diagram** ranks them. In most chemical projects the top drivers
are **product price**, **feedstock cost**, and **plant capacity /
utilisation**, not the small line items.

**Scenario analysis** bundles inputs into coherent cases - a pessimistic,
base, and optimistic set - because inputs move together (low demand often
means low price and low utilisation at once).

**Monte Carlo simulation** goes further: assign a probability distribution
to each uncertain input, sample thousands of combinations, and get a
**distribution of NPV**. Instead of one number you get the probability the
project loses money and the expected value.

A sensitivity sweep on price:

```python
import numpy as np

capex = 70.0            # MUSD
years = np.arange(1, 11)
i = 0.10                # discount rate
df = 1 / (1 + i) ** years

# base net cash flow 18 MUSD/yr; sweep +/-20% on product price,
# which moves revenue and thus net cash flow
for price_factor in (0.8, 0.9, 1.0, 1.1, 1.2):
    net = 18.0 * price_factor          # simplified: price scales net CF
    npv = -capex + np.sum(net * df)
    print(f"price {price_factor:>4}x -> NPV {npv:6.1f} MUSD")

# price 0.8x -> NPV  18.5 MUSD
# price 1.0x -> NPV  40.6 MUSD
# price 1.2x -> NPV  62.7 MUSD   (NPV is highly sensitive to price)
```

```mermaid
graph TD
    BASE["Base case estimate"] --> SENS["Sensitivity vary one input"]
    SENS --> TORN["Tornado ranks the drivers"]
    BASE --> SCEN["Scenarios low base high"]
    BASE --> MC["Monte Carlo distributions"]
    MC --> PDIST["Distribution of NPV"]
    PDIST --> PLOSS["Probability of loss"]
```

Remember: find the few inputs that swing the answer, stress them honestly,
and where it matters use Monte Carlo to turn a single NPV into a probability
of success.
