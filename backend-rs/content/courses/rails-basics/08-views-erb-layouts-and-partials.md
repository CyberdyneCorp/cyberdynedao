# Views & ERB: layouts and partials

A **view** turns controller data into HTML. Rails' default templating language
is **ERB** (Embedded Ruby): plain HTML with Ruby sprinkled in.

```erb
<%# app/views/products/index.html.erb %>
<h1>Products</h1>

<ul>
  <% @products.each do |product| %>
    <li><%= link_to product.name, product_path(product) %> — $<%= product.price %></li>
  <% end %>
</ul>
```

Two ERB tags do almost everything:

- `<%= ... %>` evaluates Ruby **and prints** the result into the page.
- `<% ... %>` evaluates Ruby **without printing** (loops, conditionals).
- `<%# ... %>` is a comment.

## Layouts: the shared shell

Every view is rendered *inside* a layout. The default is
`app/views/layouts/application.html.erb`, and `yield` is where the view's HTML is
injected:

```erb
<%# app/views/layouts/application.html.erb %>
<!DOCTYPE html>
<html>
  <head>
    <title>Blog</title>
    <%= csrf_meta_tags %>
    <%= stylesheet_link_tag "application" %>
  </head>
  <body>
    <%= yield %>          <%# the action's view goes here %>
  </body>
</html>
```

## Partials: reusable view fragments

A **partial** is a view file whose name starts with `_`. Render it to avoid
repetition:

```erb
<%# app/views/products/_product.html.erb %>
<div class="product">
  <h2><%= product.name %></h2>
  <p>$<%= product.price %></p>
</div>
```

```erb
<%# render the collection — Rails infers the _product partial %>
<%= render @products %>

<%# or render one explicitly, passing a local %>
<%= render "product", product: @product %>
```

```mermaid
flowchart TD
  Layout["application.html.erb (layout)"] --> Yield["yield"]
  Yield --> View["index.html.erb"]
  View --> Partial["_product.html.erb (rendered per item)"]
```

> **DRY views:** push any repeated markup into a partial and any non-trivial
> logic into a **helper** (`app/helpers/`). Keep templates focused on
> presentation, not computation.

**Next:** exploring it all live with the console and generators.
