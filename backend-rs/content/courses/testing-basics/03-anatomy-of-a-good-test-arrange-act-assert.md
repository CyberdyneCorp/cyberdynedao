# Anatomy of a good test: Arrange-Act-Assert

A clear test has three visible phases — **AAA**:

```python
def test_cart_total_applies_discount():
    # Arrange — set up inputs and state
    cart = Cart(items=[Item("book", 30), Item("pen", 5)])
    cart.apply_coupon("SAVE10")          # 10% off

    # Act — perform the ONE action under test
    total = cart.total()

    # Assert — check the outcome
    assert total == 31.5
```

What makes tests *good*:

- **One reason to fail.** Test a single behaviour; a failure should point at one
  thing. Multiple unrelated asserts make failures ambiguous.
- **Descriptive names.** `test_cart_total_applies_discount` tells you what broke
  from the report alone.
- **Independent & repeatable.** No test depends on another's order or leftover
  state; same result every run (the **FIRST** principles: Fast, Independent,
  Repeatable, Self-validating, Timely).
- **Deterministic.** No reliance on real time, randomness, or network — control
  those (you'll see how with test doubles in the next course).
- **Test behaviour, not implementation.** Assert *what* the code does, not *how*,
  so refactors don't break tests that should still pass.

Tests are code your team reads constantly — keep them as clean as production
code.
