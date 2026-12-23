# HTML: structure & semantics

**HTML** (HyperText Markup Language) describes the **structure and content** of a
page using **elements** written as **tags**. An element usually has an opening
tag, content, and a closing tag, and can carry **attributes**:

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <title>My Page</title>
  </head>
  <body>
    <h1>Welcome</h1>
    <p>A paragraph with a <a href="/courses">link</a>.</p>
    <img src="logo.png" alt="Company logo" />
  </body>
</html>
```

Elements **nest** to form a tree — that tree becomes the **DOM**. `<head>` holds
metadata (title, character set, links to CSS); `<body>` holds what's shown.

**Semantic HTML** means choosing tags by *meaning*, not appearance:

```html
<header>, <nav>, <main>, <article>, <section>, <footer>
<h1>…<h6>  headings   <ul>/<ol>/<li>  lists   <button>  actions
<form>, <input>, <label>  user input
```

Why semantics matter (this is the mark of a real web developer, not just
making-it-look-right):

- **Accessibility** — screen readers rely on real `<button>`, `<nav>`, and
  headings to navigate; a `<div>` you styled to look like a button is invisible
  to them.
- **SEO** — search engines understand semantic structure.
- **Maintainability** — `<nav>` says what it is; `<div class="nav">` doesn't.

The golden rule: **HTML is for meaning, not looks.** Never reach for a tag because
of how it renders — use the tag that describes the content, then style it with
CSS (next). Get the structure right and everything else has something solid to
build on.
