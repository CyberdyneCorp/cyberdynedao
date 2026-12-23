# Parameterised & data-driven tests

Copy-pasting a test five times with different inputs is noise. **Parameterised
tests** run the same logic over a table of cases, so adding a case is one line
and each case reports separately.

```python
# read-along (pytest): one test, many cases
import pytest

@pytest.mark.parametrize("value, expected", [
    (1,     "1"),
    (5,     "Buzz"),       # divisible by 5
    (3,     "Fizz"),       # divisible by 3
    (15,    "FizzBuzz"),   # both
    (0,     "FizzBuzz"),
])
def test_fizzbuzz(value, expected):
    assert fizzbuzz(value) == expected
```

Each row is reported as its own test (`test_fizzbuzz[15-FizzBuzz]`), so a
failure tells you exactly which case broke.

This shines for **boundary and equivalence testing**: pick representative inputs
from each class (negative / zero / positive, empty / one / many, just-below /
at / just-above a limit) rather than thousands of random values. A close cousin
is **table-driven tests** (popular in Go): a slice/array of `{input, expected}`
structs looped over. Same idea — data and logic separated, cases easy to extend.
The Advanced course pushes this further with **property-based testing**, which
*generates* the inputs for you.
