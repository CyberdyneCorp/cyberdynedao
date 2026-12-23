# Querying: scopes, where, order & eager loading

Active Record's query interface builds SQL from chained Ruby methods. The chain
is **lazy** - no query runs until you actually need the data.

## The building blocks

```ruby
Product.where(published: true)                 # WHERE published = true
Product.where("price > ?", 10)                 # bound parameter (safe from SQL injection)
Product.where(category: %w[books toys])        # WHERE category IN (...)
Product.where.not(category: "books")
Product.order(created_at: :desc).limit(5)
Product.select(:id, :name)
Product.find_each { |p| ... }                  # batches, for large tables

Product.count
Product.sum(:price)
Product.group(:category).count                 #=> {"books"=>3, "toys"=>5}
```

Chaining returns an `ActiveRecord::Relation`, so you compose freely:

```ruby
Product.where(published: true).where("price < ?", 50).order(:name)
```

## Scopes: named, reusable queries

A **scope** packages a common query as a method on the model:

```ruby
class Product < ApplicationRecord
  scope :published, -> { where(published: true) }
  scope :cheaper_than, ->(amount) { where("price < ?", amount) }
  scope :recent, -> { order(created_at: :desc) }
end

Product.published.cheaper_than(50).recent     # reads like English, composes like SQL
```

## The N+1 problem and eager loading

Iterating an association without preloading fires **one query per record** - the
infamous **N+1**:

```ruby
# BAD: 1 query for posts + N queries (one per post) for comments
Post.all.each { |post| puts post.comments.count }

# GOOD: 2 queries total — includes preloads the association
Post.includes(:comments).each { |post| puts post.comments.size }
```

```mermaid
flowchart TD
  Bad["Post.all (1 query)"] --> Loop["loop over N posts"]
  Loop --> NQ["+ N queries for comments (N+1!)"]
  Good["Post.includes(:comments)"] --> Two["2 queries total, preloaded"]
```

`includes` lets Rails decide between a separate preload query and a `LEFT JOIN`;
`preload` forces separate queries; `eager_load` forces the join (needed when you
filter on the associated table).

> **Find N+1 before users do.** Add the **Bullet** gem in development - it warns
> in the browser whenever a query pattern would benefit from `includes`. Eager
> loading is the single biggest easy win for Rails performance.

**Next (Advanced course):** exposing your data as a JSON API.
