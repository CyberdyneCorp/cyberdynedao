# Incremental loads must MERGE new/changed rows into existing data by key
# (update if present, insert if new) so re-running never duplicates. Build an
# idempotent upsert with pandas.

import pandas as pd

# The warehouse table as it stands after yesterday's load.
existing = pd.DataFrame({
    "user_id": [1, 2, 3],
    "name": ["ada", "bob", "cleo"],
    "updated_at": ["2026-06-12", "2026-06-12", "2026-06-12"],
})

# A new incremental batch: user 2 changed, user 4 is new (user 1,3 unchanged).
batch = pd.DataFrame({
    "user_id": [2, 4],
    "name": ["robert", "dan"],          # bob -> robert
    "updated_at": ["2026-06-13", "2026-06-13"],
})

key = "user_id"

# Upsert: keep existing rows whose key is NOT in the batch, then append the batch.
keep = existing[~existing[key].isin(batch[key])]
result = pd.concat([keep, batch], ignore_index=True).sort_values(key).reset_index(drop=True)
print("after upsert:")
print(result)

# Idempotency check: applying the SAME batch again changes nothing.
keep_again = result[~result[key].isin(batch[key])]
again = pd.concat([keep_again, batch], ignore_index=True)
print()
print("rows after re-applying the same batch:", len(again), "(unchanged -> idempotent)")
print("user 2 name is now:", result[result["user_id"] == 2]["name"].iloc[0])
