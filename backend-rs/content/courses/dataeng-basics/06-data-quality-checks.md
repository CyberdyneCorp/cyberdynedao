# A pipeline must validate its data, not just move it. Run automated quality
# checks over a batch and decide pass/fail. Uses pandas. Press Run.

import pandas as pd

batch = pd.DataFrame({
    "user_id": [1, 2, 2, 4, 5],                 # note the duplicate '2'
    "email":   ["a@x.com", "b@x.com", "b@x.com", "", "e@x.com"],  # one empty
    "age":     [30, 25, 25, 200, 41],           # 200 is out of range
    "country": ["US", "UK", "UK", "US", "ZZ"],
})
print(batch)
print()

valid_countries = ["US", "UK", "BR", "ES", "FR"]
issues = []

# Completeness: no empty emails.
empty_emails = int((batch["email"] == "").sum())
if empty_emails > 0:
    issues.append("completeness: " + str(empty_emails) + " empty email(s)")

# Uniqueness: user_id must be unique.
dupes = int(batch["user_id"].duplicated().sum())
if dupes > 0:
    issues.append("uniqueness: " + str(dupes) + " duplicate user_id(s)")

# Validity: age in [0, 120].
bad_age = int(((batch["age"] < 0) | (batch["age"] > 120)).sum())
if bad_age > 0:
    issues.append("validity: " + str(bad_age) + " age(s) out of range")

# Consistency: country in the allowed set.
bad_country = int((~batch["country"].isin(valid_countries)).sum())
if bad_country > 0:
    issues.append("consistency: " + str(bad_country) + " unknown country code(s)")

print("quality report:")
if issues:
    for i in issues:
        print("  FAIL -", i)
    print("=> BATCH REJECTED (quarantine and alert; do not load downstream)")
else:
    print("  all checks passed -> load")
