# Property-based testing in miniature: generate many random inputs and assert
# INVARIANTS hold for all of them. (numpy stands in for a generator like Hypothesis.)
import numpy as np

np.random.seed(0)

# Property 1: output is ordered.  Property 2: it's a permutation of the input.
def check_sort(xs):
    result = sorted(xs)        # the function under test
    ordered = all(result[i] <= result[i + 1] for i in range(len(result) - 1))
    same_multiset = sorted(result) == sorted(xs)
    return ordered and same_multiset

failures = []
for trial in range(500):
    n = int(np.random.randint(0, 12))
    xs = [int(v) for v in np.random.randint(-50, 50, size=n)]   # random case
    if not check_sort(xs):
        failures.append(xs)

print("trials:", 500, " failures:", len(failures))
print("sort properties hold for all generated inputs:", len(failures) == 0)

# Now a BUGGY 'unique' to see a property catch it (and 'shrink' to a small case):
# it claims to keep first-seen order, but list(set(...)) loses ordering.
def keeps_order(xs):
    seen = []
    for v in xs:
        if v not in seen:
            seen.append(v)
    buggy = list(set(xs))      # the bug: set() drops order
    return buggy == seen

counterexample = None
for trial in range(500):
    xs = [int(v) for v in np.random.randint(0, 5, size=int(np.random.randint(0, 6)))]
    if not keeps_order(xs):
        counterexample = xs
        break
print("order-preserving property — counterexample found:", counterexample)
