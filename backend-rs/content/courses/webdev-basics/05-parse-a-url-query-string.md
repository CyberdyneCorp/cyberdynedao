# Every web request carries data in the URL's query string
# (?name=Ada&role=admin). Servers must parse it into structured data. Build the
# parser by hand (the same logic every web framework runs). Pure builtins.

def parse_query(qs):
    # Drop a leading '?' if present.
    if qs.startswith("?"):
        qs = qs[1:]
    params = {}
    for pair in qs.split("&"):
        if pair == "":
            continue
        if "=" in pair:
            key, value = pair.split("=", 1)
        else:
            key, value = pair, ""          # a bare flag like ?debug
        # Repeated keys (?tag=a&tag=b) collect into a list.
        if key in params:
            existing = params[key]
            if isinstance(existing, list):
                params[key] = existing + [value]
            else:
                params[key] = [existing, value]
        else:
            params[key] = value
    return params

print(parse_query("?name=Ada&role=admin"))
print(parse_query("q=web+dev&page=2&tag=js&tag=css"))
print(parse_query("?debug&verbose"))
# Real frameworks also URL-decode %20 etc. and split on ';' — same core idea.
