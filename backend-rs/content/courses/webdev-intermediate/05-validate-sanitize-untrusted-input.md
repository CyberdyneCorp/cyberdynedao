# The #1 rule of backend web dev: never trust the client. Every request body
# must be validated before use. Build a small validator for a signup payload.
# Pure builtins.

def validate_signup(data):
    errors = []

    # Required fields present?
    for field in ["email", "username", "age"]:
        if field not in data or data[field] == "":
            errors.append("missing field: " + field)

    # Email looks plausible (a real app uses a stricter check).
    email = data.get("email", "")
    if email != "" and ("@" not in email or "." not in email):
        errors.append("invalid email")

    # Username length and characters.
    username = data.get("username", "")
    if username != "" and (len(username) < 3 or len(username) > 20):
        errors.append("username must be 3-20 chars")

    # Age must be an integer in range (clients send strings!).
    age = data.get("age", "")
    if str(age).isdigit():
        if int(age) < 13 or int(age) > 120:
            errors.append("age out of range")
    elif age != "":
        errors.append("age must be a number")

    return errors

good = {"email": "ada@example.com", "username": "ada99", "age": "30"}
bad = {"email": "not-an-email", "username": "x", "age": "200"}
missing = {"email": "bob@x.com"}

for name, payload in [("good", good), ("bad", bad), ("missing", missing)]:
    errs = validate_signup(payload)
    print(name, "->", "OK" if not errs else errs)
# Reject invalid input with 400/422 BEFORE it touches your database or logic.
