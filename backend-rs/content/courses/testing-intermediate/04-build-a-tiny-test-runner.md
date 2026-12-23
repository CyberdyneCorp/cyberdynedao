# Frameworks like pytest do three things: discover tests, run them isolating
# failures, and report. Here's that core in ~20 lines — no library needed.

# The functions under test:
def add(a, b):
    return a + b

def divide(a, b):
    return a / b

# A collection of named test cases (name, callable):
def t_add_positive():
    assert add(2, 3) == 5

def t_add_negative():
    assert add(-1, -1) == -2

def t_divide():
    assert divide(10, 2) == 5

def t_divide_by_zero_raises():
    raised = False
    try:
        divide(1, 0)
    except ZeroDivisionError:
        raised = True
    assert raised, "expected ZeroDivisionError"

def t_buggy_on_purpose():
    assert add(2, 2) == 5        # this one is wrong, to show a failure report

tests = [
    ("add_positive", t_add_positive),
    ("add_negative", t_add_negative),
    ("divide", t_divide),
    ("divide_by_zero_raises", t_divide_by_zero_raises),
    ("buggy_on_purpose", t_buggy_on_purpose),
]

passed, failed = 0, 0
for name, test in tests:
    try:
        test()
        passed = passed + 1
        print("PASS", name)
    except AssertionError as e:
        failed = failed + 1
        print("FAIL", name, "(assertion)", str(e))
    except Exception as e:
        failed = failed + 1
        print("ERROR", name, str(e))

print("\\n--- summary:", passed, "passed,", failed, "failed ---")
# A real runner adds discovery (find t_*), fixtures, and a non-zero exit on failure.
