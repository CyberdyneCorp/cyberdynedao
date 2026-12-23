# Test frameworks: pytest & unittest

You *can* test with bare `assert` (you just did), but a **framework** finds your
tests, runs them, isolates failures, and reports nicely. In Python the two
standards:

**pytest** — concise, the community favourite. Plain functions + plain `assert`
(it rewrites asserts to show rich failure detail):

```python
# read-along (pytest isn't in the sandbox) — pip install pytest, then `pytest`
import pytest

def test_add():
    assert add(2, 3) == 5

def test_divide_by_zero_raises():
    with pytest.raises(ZeroDivisionError):
        divide(1, 0)

@pytest.fixture
def cart():                 # reusable setup, injected into tests
    return Cart()
```

**unittest** — built into the standard library, class-based (xUnit style):

```python
import unittest

class TestMath(unittest.TestCase):
    def setUp(self):
        self.calc = Calculator()
    def test_add(self):
        self.assertEqual(self.calc.add(2, 3), 5)
```

Both give you **fixtures/setup** (shared, isolated setup), **assertions** with
good messages, **test discovery** (auto-find `test_*`), and machine-readable
reports for CI. pytest's brevity and plugin ecosystem make it the usual choice
for new projects; unittest needs no install. Either way the *ideas* are what you
already learned — frameworks just make running them pleasant.
