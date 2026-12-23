# Views in depth: partials, helpers & layouts

You met partials, helpers, and layouts in Basics. Here's how to use them well so
your views stay clean as the app grows.

## Partials with locals (and a collection)

Pass data into a partial as **locals** - explicit beats relying on instance
variables:

```erb
<%# app/views/products/_card.html.erb %>
<article class="card">
  <h3><%= product.name %></h3>
  <p class="price"><%= number_to_currency(product.price) %></p>
  <% if highlight %>
    <span class="badge">Featured</span>
  <% end %>
</article>
```

```erb
<%# render one with locals %>
<%= render "card", product: @product, highlight: true %>

<%# render a collection efficiently (Rails caches the lookup) %>
<%= render partial: "card", collection: @products, as: :product, locals: { highlight: false } %>
```

## Helpers: logic out of templates

Helper methods live in `app/helpers/` and are available in every view. Move any
formatting or branching out of ERB:

```ruby
# app/helpers/products_helper.rb
module ProductsHelper
  def stock_badge(product)
    if product.stock.zero?
      content_tag(:span, "Sold out", class: "badge badge-red")
    else
      content_tag(:span, "In stock", class: "badge badge-green")
    end
  end
end
```

```erb
<%= stock_badge(@product) %>
```

Built-in helpers do a lot already: `link_to`, `form_with`, `number_to_currency`,
`pluralize`, `time_ago_in_words`, `truncate`, `image_tag`.

## Multiple layouts and content_for

A layout can capture content from a view with `content_for`/`yield(:name)`:

```erb
<%# in a view %>
<% content_for :sidebar do %>
  <nav>...</nav>
<% end %>
```

```erb
<%# in the layout %>
<aside><%= yield :sidebar %></aside>
<main><%= yield %></main>
```

```mermaid
flowchart TD
  Action["controller action"] --> Layout["layout (yield, yield :sidebar)"]
  Layout --> View["view template"]
  View --> P1["_card partial (per product)"]
  View --> H1["helper methods"]
```

> **A clean view does no thinking.** If an ERB template has `if/else` branches or
> calculations, that logic belongs in a **helper** (presentation) or the
> **model/decorator** (domain). Templates should read like markup with values
> dropped in.

**Next:** letting users sign in - authentication.
