# Your first Python script — edit it and press Run.
# Goal: summarise a small dataset of scores.

scores = [88, 72, 95, 64, 80, 91]

print(f"count:   {len(scores)}")
print(f"highest: {max(scores)}")
print(f"lowest:  {min(scores)}")
print(f"average: {sum(scores) / len(scores):.1f}")

# A comprehension to find who passed (>= 70):
passed = [s for s in scores if s >= 70]
print(f"passed:  {len(passed)} of {len(scores)}")

# Try it yourself:
#   1. Add a score of 100 and re-run — watch the average move.
#   2. Print the scores sorted high-to-low: sorted(scores, reverse=True)
