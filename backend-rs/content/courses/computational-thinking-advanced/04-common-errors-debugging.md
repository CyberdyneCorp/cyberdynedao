# Every programmer makes mistakes — the skill is finding and fixing them
# CALMLY. This lab reproduces the most common beginner errors (safely) and
# shows the fix for each, so the error messages become familiar friends.

# --- Error 1: forgetting to convert input() text to a number ---
# input() always returns a str; "20" + 1 is a TypeError.
age_text = "20"                       # imagine: age_text = input("Age: ")
try:
    broken = age_text + 1             # str + int -> TypeError
except TypeError as e:
    print("Error 1 (no conversion):", type(e).__name__)
age = int(age_text) + 1               # FIX: convert first
print("  fixed ->", age)
assert age == 21

# --- Error 2: '=' (assign) vs '==' (compare) ---
# 'if nota = 10:' is a SyntaxError; the comparison you meant is '=='.
nota = 10
print("Error 2: 'if nota = 10' is a SyntaxError; use 'nota == 10' ->", nota == 10)
assert (nota == 10) is True

# --- Error 3: division by zero ---
total, count = 50.0, 0
try:
    mean = total / count              # ZeroDivisionError
except ZeroDivisionError as e:
    print("Error 3 (divide by zero):", type(e).__name__)
mean = total / count if count > 0 else 0.0   # FIX: guard count > 0
print("  guarded mean ->", mean)
assert mean == 0.0

# --- Error 4: inconsistent names ---
# 'salarioMinimo' then 'salario_minimo' -> NameError. Use ONE name everywhere.
salario_minimo = 1400.0
print("Error 4: pick one name; salario_minimo =", salario_minimo)

# Debugging checklist: read the error TYPE and LINE, print the variables, test
# with small easy numbers, and desk-check before blaming the computer.
print("\nAll error fixes verified ✓")
