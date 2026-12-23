# The Rails console & generators

Two tools make Rails fast to learn and build with: an interactive console wired
into your app, and generators that write boilerplate for you.

## The Rails console

`bin/rails console` (or `bin/rails c`) opens an IRB session with your whole app
loaded - models, helpers, the database, everything.

```bash
bin/rails console
```

```ruby
# Inside the console — full access to your models:
Product.count
#=> 3

p = Product.create(name: "Gadget", price: 19.99)
#=> #<Product id: 4, name: "Gadget", ...>

Product.where("price > ?", 10).pluck(:name)
#=> ["Widget", "Gadget"]

# Use the sandbox to roll back everything you do on exit:
# bin/rails console --sandbox
```

It is the best way to learn Active Record: try a query, see the SQL Rails
generates, and inspect the result immediately.

## Generators

Generators scaffold files following all the conventions.

```bash
# A controller with given actions + matching views
bin/rails g controller Pages home about

# A migration only (no model)
bin/rails g migration AddStockToProducts stock:integer

# The big one: a full CRUD slice (model + migration + controller + views + routes)
bin/rails g scaffold Article title:string body:text
bin/rails db:migrate
```

`scaffold` is the fastest way to see a working CRUD feature end to end.
Generated something by mistake? Undo it symmetrically:

```bash
bin/rails destroy scaffold Article
```

## The everyday loop

```mermaid
flowchart LR
  Gen["bin/rails g ..."] --> Migrate["bin/rails db:migrate"]
  Migrate --> Console["bin/rails console (poke the model)"]
  Console --> Server["bin/rails server (see it in the browser)"]
  Server --> Gen
```

> **Generators are a starting point, not a cage.** Scaffold to learn the shape
> of a feature, then delete the parts you don't need and write the rest by hand.
> Read the generated code - it teaches you the conventions.

**Next (Intermediate course):** wiring models together with associations.
