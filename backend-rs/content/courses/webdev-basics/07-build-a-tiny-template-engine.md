# Servers turn data + a template into HTML. Template engines (Jinja, Handlebars,
# JSX) all do the same core job: substitute {{ placeholders }} with values and
# escape them so data can't inject markup. Build a minimal one. Pure builtins.

def render(template, data):
    result = template
    for key in data:
        # Always escape interpolated data so it can't inject markup.
        raw = str(data[key])
        value = raw.replace("&", "&amp;").replace("<", "&lt;")
        value = value.replace(">", "&gt;").replace(chr(34), "&quot;")
        token = "{{" + key + "}}"
        result = result.replace(token, value)
    return result

page = "<h1>Hello {{name}}</h1><p>Role: {{role}}. Posts: {{posts}}.</p>"
print(render(page, {"name": "Ada", "role": "admin", "posts": 42}))

# Escaping is what stops a name like '<script>' from becoming live HTML:
attack = {"name": "<script>alert('xss')</script>", "role": "guest", "posts": 0}
print(render(page, attack))
# The script tag is rendered as harmless text, not executed — that's XSS defence.
