# Property-based testing

Example-based tests check specific inputs you thought of. **Property-based
testing** flips it: you state a **property** that must hold for *all* inputs, and
the framework (Hypothesis in Python, QuickCheck's descendants elsewhere)
**generates hundreds of random inputs** trying to break it.

You don't assert exact outputs — you assert **invariants**:

- **Round-trip** — `decode(encode(x)) == x` for any `x`.
- **Idempotence** — `sort(sort(x)) == sort(x)`.
- **Commutativity / equivalence** — `add(a, b) == add(b, a)`; your fast function
  agrees with a slow obvious reference.
- **Structural** — the output of `sort` is ordered and a permutation of the input.

```python
# read-along (Hypothesis): generate ints, check a property
from hypothesis import given, strategies as st

@given(st.lists(st.integers()))
def test_sorted_is_ordered_and_same_multiset(xs):
    result = sorted(xs)
    assert all(result[i] <= result[i+1] for i in range(len(result)-1))
    assert sorted(result) == sorted(xs)     # same elements
```

The superpower: it explores edge cases you'd never enumerate — empty lists,
duplicates, huge/negative numbers, weird Unicode — and when it finds a failure,
it **shrinks** it to the *minimal* reproducing input (e.g. `[0, -1]`), making the
bug obvious. You'll run a property check next. It complements example tests, it
doesn't replace them — use it where clear invariants exist.
