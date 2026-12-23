# What is Rails: MVC & convention over configuration

**Ruby on Rails** is a full-stack web framework written in Ruby. It gives you a
database layer, a routing system, controllers, a view/templating engine, and a
mountain of conventions so you write *application* code, not plumbing. Created by
David Heinemeier Hansson in 2004, its two guiding ideas still define it:

- **Convention over Configuration (CoC).** Follow the naming conventions and
  Rails wires things up for you - a `Product` model maps to a `products` table,
  the `ProductsController` renders templates in `app/views/products/`. No XML,
  no config files for the common case.
- **Don't Repeat Yourself (DRY).** Each piece of knowledge lives in one place.

## The MVC request lifecycle

Rails is a **Model-View-Controller** framework. A browser request flows through
the router to a controller action, which talks to a model (the database) and
renders a view back to the browser.

```mermaid
flowchart LR
  Browser["Browser request"] --> Router["Router (config/routes.rb)"]
  Router --> Controller["Controller action"]
  Controller --> Model["Model (Active Record)"]
  Model --> DB[("Database")]
  Model --> Controller
  Controller --> View["View (ERB template)"]
  View --> Browser
```

- **Model** - business logic and data. In Rails that's **Active Record**: one
  class per table, e.g. `class Product < ApplicationRecord`.
- **View** - what the user sees. ERB (`.html.erb`) templates render HTML.
- **Controller** - the traffic cop. It receives the request, calls models, and
  picks a view to render.

## The pieces, named

```ruby
# app/models/product.rb        — the Model
class Product < ApplicationRecord
end

# app/controllers/products_controller.rb — the Controller
class ProductsController < ApplicationController
  def index
    @products = Product.all          # ask the model
  end                                # then render app/views/products/index.html.erb
end
```

> **Why it matters:** because everything has a conventional place, any Rails
> developer can open your project and immediately know where the model, the
> controller, and the view for "products" live. That shared vocabulary is what
> makes Rails teams fast.

**Next:** creating a brand-new app with `rails new` and touring its layout.
