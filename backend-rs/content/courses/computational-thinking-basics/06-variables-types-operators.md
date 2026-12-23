# A VARIABLE is a name that stores a value in memory. In Python you don't
# declare a type up front — the type is decided by the value you assign.
# The four basic types:
age = 20          # int   — whole numbers, counts
weight = 87.4     # float — numbers with decimals
name = "Ana"      # str   — text (words and sentences)
passed = True     # bool  — True / False

print("age:", age, type(age).__name__)
print("weight:", weight, type(weight).__name__)
print("name:", name, type(name).__name__)
print("passed:", passed, type(passed).__name__)
assert type(age).__name__ == "int"
assert type(weight).__name__ == "float"

# --- Arithmetic operators ---
print("\nArithmetic:")
print("10 + 2  =", 10 + 2)       # add        -> 12
print("10 - 2  =", 10 - 2)       # subtract   -> 8
print("10 * 2  =", 10 * 2)       # multiply   -> 20
print("10 / 4  =", 10 / 4)       # true div   -> 2.5 (always a float)
print("10 // 4 =", 10 // 4)      # floor div  -> 2
print("10 % 4  =", 10 % 4)       # remainder  -> 2
print("2 ** 3  =", 2 ** 3)       # power      -> 8
assert 10 / 4 == 2.5
assert 10 // 4 == 2
assert 10 % 4 == 2
assert 2 ** 3 == 8

# --- Relational operators yield a bool: >  >=  <  <=  ==  != ---
print("\nRelational & logical:")
print("age >= 18           ->", age >= 18)        # True
print("age == 18           ->", age == 18)        # False
print("age != 18           ->", age != 18)        # True

# --- Logical operators combine booleans: and / or / not ---
has_id = True
average = 7.0
print("age >= 18 and has_id->", age >= 18 and has_id)          # True
print("average>=7 or >=6   ->", average >= 7 or average >= 6)  # True
print("not has_id          ->", not has_id)                    # False
assert (age >= 18 and has_id) is True
assert (not has_id) is False

# Two classic traps:
#   '='  ASSIGNS a value, while '=='  COMPARES — never confuse them in an if.
#   '/'  always gives a float (10 / 5 -> 2.0); use '//' for an integer quotient.
print("\n10 / 5 =", 10 / 5, "(a float)  vs  10 // 5 =", 10 // 5, "(an int)")
print("\nAll type/operator checks passed ✓")
