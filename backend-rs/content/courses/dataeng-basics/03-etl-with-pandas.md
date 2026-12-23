# A real ETL: extract raw records, transform (clean + enrich + derive), and
# 'load' an aggregated result. The sandbox ships pandas. Press Run.

import pandas as pd

# EXTRACT — raw, messy source records (as you'd get from an API/CSV).
raw = [
    {"order_id": 1, "user": "ada",  "country": "us", "amount": "120.50", "status": "paid"},
    {"order_id": 2, "user": "Bob",  "country": "US", "amount": "80",     "status": "paid"},
    {"order_id": 3, "user": "ada",  "country": "uk", "amount": "",       "status": "failed"},
    {"order_id": 4, "user": "cleo", "country": "uk", "amount": "200.00", "status": "paid"},
    {"order_id": 5, "user": "Bob",  "country": "us", "amount": "45.25",  "status": "paid"},
]
df = pd.DataFrame(raw)
print("EXTRACTED:")
print(df)

# TRANSFORM — clean and standardise.
df["amount"] = pd.to_numeric(df["amount"], errors="coerce")   # "" -> NaN
df["user"] = df["user"].str.lower()                            # normalise names
df["country"] = df["country"].str.upper()                      # standardise codes
df = df[df["status"] == "paid"]                                # keep successful orders
df = df.dropna(subset=["amount"])                              # drop unusable rows

print()
print("TRANSFORMED (clean, paid only):")
print(df)

# LOAD — the gold table: revenue per country.
revenue = df.groupby("country")["amount"].sum().reset_index()
revenue = revenue.rename(columns={"amount": "revenue"})
print()
print("LOADED (revenue by country):")
print(revenue)
print("total revenue:", round(df["amount"].sum(), 2))
