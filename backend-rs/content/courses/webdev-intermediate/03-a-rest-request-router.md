# Every web framework has a ROUTER: it maps an incoming (method, path) to the
# right handler, capturing path parameters like /courses/42. Build one with plain
# string matching (no regex). Pure builtins.

# Routes are (method, pattern) -> handler name. ':x' marks a path parameter.
routes = [
    ("GET", "/courses", "list_courses"),
    ("POST", "/courses", "create_course"),
    ("GET", "/courses/:id", "get_course"),
    ("DELETE", "/courses/:id", "delete_course"),
    ("GET", "/courses/:id/lessons/:lessonId", "get_lesson"),
]

def match(method, path, routes):
    path_parts = path.strip("/").split("/")
    for route_method, pattern, handler in routes:
        if route_method != method:
            continue
        pattern_parts = pattern.strip("/").split("/")
        if len(pattern_parts) != len(path_parts):
            continue
        params = {}
        ok = True
        for i in range(len(pattern_parts)):
            seg = pattern_parts[i]
            if seg.startswith(":"):
                params[seg[1:]] = path_parts[i]      # capture the parameter
            elif seg != path_parts[i]:
                ok = False
                break
        if ok:
            return handler, params
    return None, None

for method, path in [
    ("GET", "/courses"),
    ("GET", "/courses/42"),
    ("DELETE", "/courses/42"),
    ("GET", "/courses/42/lessons/7"),
    ("POST", "/courses/42"),        # no matching route -> 404
]:
    handler, params = match(method, path, routes)
    if handler is None:
        print(method, path, "-> 404 Not Found")
    else:
        print(method, path, "->", handler, params)
