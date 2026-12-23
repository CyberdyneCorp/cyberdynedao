# Percentages are just multiplication. To ADD 10% multiply by 1.10; to take
# 10% OFF multiply by 0.90. Why? A percentage is a fraction of 100:
#   10%  = 10 / 100 = 0.10
#   100% + 10% = 1 + 0.10 = 1.10   (a 10% raise)
#   100% - 10% = 1 - 0.10 = 0.90   (a 10% discount)
# In a real program: value = float(input("Enter a value: "))

# --- Input (literal example value) ---
value = 1000.0

# --- Processing ---
raised = value * 1.10        # +10%
discounted = value * 0.90    # -10%

# --- Output ---
print(f"Original value:     {value:.2f}")
print(f"After +10% raise:   {raised:.2f}")
print(f"After -10% discount:{discounted:.2f}")

assert raised == 1100.0      # 1000 * 1.10
assert discounted == 900.0   # 1000 * 0.90

# A general helper for any percentage, using the same idea:
percent = 15.0
factor = 1 + percent / 100        # 1.15 for a 15% raise
print(f"\n{percent:.0f}% raise on 200 ->", round(200 * factor, 2))
assert round(200 * factor, 2) == 230.0

# The other arithmetic operators, for reference:
print("\nfloor division 10 // 4 =", 10 // 4)   # 2
print("remainder    10 %  4 =", 10 % 4)        # 2
print("power        2  ** 3 =", 2 ** 3)        # 8
print("\nAll percentage checks passed ✓")
