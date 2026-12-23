# XSS happens when user data is inserted into a page as live HTML. The defence
# is context-aware escaping. Build an escaper and an attribute-safe encoder and
# watch a payload get neutralised. Pure builtins.

def escape_html(text):
    # For inserting text into element content.
    out = text.replace("&", "&amp;")
    out = out.replace("<", "&lt;")
    out = out.replace(">", "&gt;")
    return out

def escape_attr(text):
    # For inserting into an attribute value (quotes matter too).
    out = text.replace("&", "&amp;")
    out = out.replace("<", "&lt;")
    out = out.replace(">", "&gt;")
    out = out.replace(chr(34), "&quot;")     # "
    out = out.replace("'", "&#39;")
    return out

payloads = [
    "<script>steal(document.cookie)</script>",
    "\" onmouseover=\"alert(1)",              # tries to break out of an attribute
    "normal user text",
]

print("rendering user input into <div> content and an attribute:")
for p in payloads:
    print()
    print("  raw      :", p)
    print("  in body  : <div>" + escape_html(p) + "</div>")
    print("  in attr  : <input value=" + chr(34) + escape_attr(p) + chr(34) + ">")
# After escaping, the angle brackets and quotes are inert text — the browser can
# no longer be tricked into starting a <script> or a new attribute.
