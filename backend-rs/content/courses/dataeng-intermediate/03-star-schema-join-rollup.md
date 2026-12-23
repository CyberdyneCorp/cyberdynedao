# Analytics = join the fact table to dimensions, then aggregate ('roll up').
# Here: orders (fact) joined to product and date dimensions, summarised by
# category and month. Uses pandas.

import pandas as pd

# FACT: one row per order line (measures + foreign keys).
fact = pd.DataFrame({
    "order_id": [1, 2, 3, 4, 5, 6],
    "product_id": [10, 20, 10, 30, 20, 30],
    "date_id": [1, 1, 2, 2, 2, 3],
    "quantity": [2, 1, 5, 1, 3, 2],
})

# DIMENSIONS: descriptive context.
dim_product = pd.DataFrame({
    "product_id": [10, 20, 30],
    "name": ["Widget", "Gadget", "Gizmo"],
    "category": ["tools", "electronics", "electronics"],
    "price": [9.0, 25.0, 40.0],
})
dim_date = pd.DataFrame({
    "date_id": [1, 2, 3],
    "month": ["2026-01", "2026-01", "2026-02"],
})

# JOIN fact -> dimensions (star join).
star = fact.merge(dim_product, on="product_id").merge(dim_date, on="date_id")
star["revenue"] = star["quantity"] * star["price"]
print("joined star (fact + dims):")
print(star[["order_id", "name", "category", "month", "quantity", "revenue"]])

# ROLL UP: revenue by category and month.
rollup = star.groupby(["month", "category"])["revenue"].sum().reset_index()
print()
print("revenue by month and category:")
print(rollup)
print()
print("revenue by category (all time):")
print(star.groupby("category")["revenue"].sum().reset_index())
