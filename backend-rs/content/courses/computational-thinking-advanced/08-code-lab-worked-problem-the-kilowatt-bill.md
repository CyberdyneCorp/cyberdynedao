# WORKED PROBLEM (exam style):
# "100 kWh cost one seventh of the minimum salary. Given the minimum salary and
#  the kilowatts used, compute the price per kWh, the total, and the total with
#  a 10% discount."
#
# Reasoning (do this BEFORE coding):
#   100 kWh = salary / 7
#   1   kWh = (salary / 7) / 100 = salary / 700
#   total        = price_per_kWh * quantity
#   with_discount = total * 0.90        (a 10% discount)
#
# In a real program:
#   salary    = float(input("Minimum salary: R$ "))
#   kilowatts = float(input("Kilowatts used: "))

# --- 1. Input (literal example values) ---
salary = 1400.0       # makes price_per_kWh exactly 2.00 for an easy check
kilowatts = 150.0

# --- 2. Processing ---
price_per_kwh = salary / 700
total = price_per_kwh * kilowatts
with_discount = total * 0.90

# --- 3. Output ---
print(f"Price per kWh:        R$ {price_per_kwh:.2f}")
print(f"Total:                R$ {total:.2f}")
print(f"Total with 10% off:   R$ {with_discount:.2f}")

# Desk-check: 1400/700 = 2.00; 2.00 * 150 = 300.00; 300 * 0.90 = 270.00
assert price_per_kwh == 2.0
assert total == 300.0
assert with_discount == 270.0

# Confirm the relationship "100 kWh = salary / 7":
assert round(price_per_kwh * 100, 2) == round(salary / 7, 2)

print("\nAll kilowatt-bill checks passed ✓")
