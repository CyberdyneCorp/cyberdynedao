# Simulate how string-concatenated queries get hijacked — and how
# parameterised queries stop it. (No real DB; we just build the query string.)

def vulnerable_query(username):
    # DANGER: user input concatenated straight into SQL.
    return "SELECT * FROM users WHERE name = '" + username + "'"

def safe_query(username):
    # The query template is fixed; the value is bound separately (shown as ?).
    template = "SELECT * FROM users WHERE name = ?"
    return template, (username,)

# A normal user:
print("normal  :", vulnerable_query("alice"))

# An attacker's input ends the string and appends 'OR 1=1' (always true) +
# a comment (--) to swallow the rest:
attack = "x' OR '1'='1"
print("attacked:", vulnerable_query(attack))
print("  -> the WHERE clause is now always true: the attacker dumps every row!")

# Parameterised: the input can NEVER change the query's structure.
tmpl, params = safe_query(attack)
print("safe    :", tmpl, "with bound params", params)
print("  -> the malicious text is treated as a literal name, matching nothing.")
