# Performance: N+1, includes & caching

Two techniques cover most Rails performance work: eliminating **N+1 queries** and
**caching** rendered output.

## Killing N+1 with includes

As seen in the Intermediate course, looping an association without preloading
fires one query per record. Preload with `includes`:

```ruby
# BAD — N+1
@posts = Post.all
# in the view: post.author.name and post.comments.size → extra queries each

# GOOD — preload both associations up front
@posts = Post.includes(:author, :comments)
```

Detect them automatically with the **Bullet** gem in development; for nested
associations preload deeply: `includes(comments: :author)`.

## Fragment caching

Cache a rendered chunk of a view keyed by the record. When the record changes,
its `updated_at` changes, the cache key changes, and Rails re-renders just that
fragment:

```erb
<% cache @product do %>
  <article>
    <h2><%= @product.name %></h2>
    <p><%= number_to_currency(@product.price) %></p>
  </article>
<% end %>
```

## Russian-doll caching

Nest caches so an inner change only busts the inner fragment, while the outer
fragment reuses the unchanged inner ones. Set up `touch` so a child change
bumps the parent's `updated_at`:

```ruby
class Comment < ApplicationRecord
  belongs_to :post, touch: true     # editing a comment touches the post
end
```

```erb
<% cache @post do %>                    <%# outer doll %>
  <h1><%= @post.title %></h1>
  <% @post.comments.each do |comment| %>
    <% cache comment do %>              <%# inner dolls %>
      <%= render comment %>
    <% end %>
  <% end %>
<% end %>
```

```mermaid
flowchart TD
  Outer["cache @post (outer doll)"] --> Inner1["cache comment 1"]
  Outer --> Inner2["cache comment 2"]
  Inner2 --> Edit["edit comment 2 → touch: true bumps post.updated_at"]
  Edit --> Rebuild["only comment 2 + outer wrapper re-render"]
```

Other levers: `counter_cache` to avoid `COUNT` queries, database indexes on
columns you filter/sort by, and a low-level cache for expensive computations:

```ruby
Rails.cache.fetch("stats/top_products", expires_in: 1.hour) do
  Product.expensive_ranking      # runs only on a cache miss
end
```

> **Measure first.** Use the development log (it prints every query and its time)
> and tools like `rack-mini-profiler` to find the real bottleneck. Most slowness
> is N+1 queries or a missing index - fix those before reaching for caching.

**Next:** proving it works - testing.
