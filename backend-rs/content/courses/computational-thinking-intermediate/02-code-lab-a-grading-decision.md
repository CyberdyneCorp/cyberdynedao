# Turn the if / elif / else flowchart into running code. We classify several
# grades to prove every branch works.
# In a real program: grade = float(input("Enter the grade: "))

def classify(grade):                 # one small function; we call it below
    if grade >= 7:
        return "Pass"
    elif grade >= 5:
        return "Retake"
    else:
        return "Fail"

# --- exercise every branch with literal example values ---
cases = [
    (9.0, "Pass"),
    (7.0, "Pass"),      # boundary: >= 7 is a pass
    (6.0, "Retake"),
    (5.0, "Retake"),    # boundary: >= 5 is a retake
    (4.0, "Fail"),
]

for grade, expected in cases:
    result = classify(grade)
    print(f"grade {grade:>4} -> {result}")
    assert result == expected, f"grade {grade} should be {expected}"

print("\nAll branches behaved correctly ✓")
# Boundaries matter: try changing >= 7 to > 7 and see grade 7.0 flip to Retake.
