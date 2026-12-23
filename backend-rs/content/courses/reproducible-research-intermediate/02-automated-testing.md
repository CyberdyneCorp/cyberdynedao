
# Automated testing

Scientific bugs are quiet — a wrong sign or off-by-one still produces plausible
numbers. **Automated tests** encode expected behaviour so regressions are caught
the moment they appear.

```python
# test_stats.py  (pytest)
import numpy as np
from mystats import zscore

def test_zscore_mean_is_zero():
    x = np.array([2.0, 4.0, 4.0, 4.0, 6.0])
    assert np.isclose(zscore(x).mean(), 0.0)

def test_zscore_unit_std():
    x = np.random.default_rng(0).normal(size=1000)
    assert np.isclose(zscore(x).std(), 1.0, atol=1e-2)
```

```bash
pytest -q            # discovers and runs every test_*.py
```

Useful test types for research code:

- **Unit tests** check one function against known inputs/outputs.
- **Property tests** assert invariants ("a normalised vector has norm 1") over
  many random inputs (Hypothesis).
- **Regression tests** lock in a previously correct numeric result.

Test value rises sharply with even modest coverage, then sees diminishing
returns near 100% — aim for the parts where a bug would corrupt a result.

```plot
{"title": "Bugs caught vs. test coverage", "xLabel": "Coverage (fraction)", "yLabel": "Bugs caught (fraction)", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(0.3/x)^2)", "label": "caught", "color": "#16a34a"}]}
```

**Next:** turning many steps into one reproducible build.
