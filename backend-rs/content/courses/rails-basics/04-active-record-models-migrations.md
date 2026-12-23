# Active Record models & migrations

**Active Record** is Rails' ORM (object-relational mapper). A Ruby class maps to
a database table; an instance maps to a row; attributes map to columns. You
rarely write SQL.

## Generating a model

```bash
bin/rails generate model Product name:string price:decimal published:boolean
# short form: bin/rails g model Product name:string price:decimal
```

This creates the model class **and** a migration:

```ruby
# db/migrate/20260101120000_create_products.rb
class CreateProducts < ActiveRecord::Migration[7.1]
  def change
    create_table :products do |t|
      t.string  :name
      t.decimal :price, precision: 10, scale: 2
      t.boolean :published, default: false, null: false

      t.timestamps           # adds created_at and updated_at
    end
  end
end
```

**Migrations** are versioned, reversible instructions for changing the schema.
Run them with:

```bash
bin/rails db:migrate        # apply pending migrations
bin/rails db:rollback       # undo the last one
```

`db/schema.rb` is regenerated to reflect the current schema - it is the source
of truth a fresh checkout loads with `bin/rails db:schema:load`.

## Using the model (CRUD)

```ruby
# Create
product = Product.create(name: "Widget", price: 9.99)

# Read
Product.find(1)              # by primary key (raises if missing)
Product.find_by(name: "Widget")
Product.where(published: true).order(created_at: :desc)

# Update
product.update(price: 12.50)

# Delete
product.destroy
```

## The conventions that make it "just work"

```mermaid
flowchart LR
  Class["class Product"] -->|maps to| Table["products table"]
  Instance["a Product instance"] -->|maps to| Row["one row"]
  Attr["product.name"] -->|maps to| Col["name column"]
```

- Class name is **singular, CamelCase** (`Product`); table is **plural,
  snake_case** (`products`).
- The primary key is `id`; timestamps are `created_at` / `updated_at`.

> **Migrations vs. schema:** never edit `db/schema.rb` by hand. Change the
> database only through migrations so every environment - and every teammate -
> applies the *same* steps in the same order.

**Next:** routing requests to controller actions.
