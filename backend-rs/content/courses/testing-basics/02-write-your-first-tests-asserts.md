# A test is just code that checks code. The core tool is `assert`:
# assert <condition>, "message if it fails". Press Run — all should pass.

def is_leap_year(year):
    # Leap if divisible by 4, except centuries unless divisible by 400.
    return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)

# --- tests: cover normal cases AND edge cases ---
# (the function under test is passed in as `leap` so each test is self-contained)
def test_typical_leap(leap):
    assert leap(2024) is True
    assert leap(2023) is False

def test_century_rule(leap):
    assert leap(1900) is False    # divisible by 100, not 400
    assert leap(2000) is True     # divisible by 400 -> leap

def test_edges(leap):
    assert leap(0) is True
    assert leap(1) is False

tests = [
    ("typical leap years", test_typical_leap),
    ("century rule", test_century_rule),
    ("edge cases", test_edges),
]
for name, test in tests:
    test(is_leap_year)                     # raises AssertionError if a check fails
    print("PASS", name)                    # reached only if no assert tripped

print("All tests passed ✓")
# Try breaking is_leap_year (e.g. drop the % 400 rule) and re-run — a test fails.
