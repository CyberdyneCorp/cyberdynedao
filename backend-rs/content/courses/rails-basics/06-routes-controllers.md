# Routes & controllers

The **router** maps an incoming HTTP request (verb + path) to a controller
**action** (a public method). It lives in `config/routes.rb`.

```mermaid
flowchart LR
  Req["GET /products/1"] --> Router["routes.rb"]
  Router --> Action["ProductsController#show"]
  Action --> Params["params[:id] == \"1\""]
  Action --> Render["render show.html.erb"]
```

## RESTful resources

One line generates the seven conventional routes for a resource:

```ruby
# config/routes.rb
Rails.application.routes.draw do
  resources :products
  root "products#index"        # GET / → ProductsController#index
end
```

`resources :products` creates:

| HTTP verb | Path | Action | Purpose |
|-----------|------|--------|---------|
| GET | `/products` | `index` | list all |
| GET | `/products/new` | `new` | blank form |
| POST | `/products` | `create` | create one |
| GET | `/products/:id` | `show` | show one |
| GET | `/products/:id/edit` | `edit` | edit form |
| PATCH/PUT | `/products/:id` | `update` | save changes |
| DELETE | `/products/:id` | `destroy` | delete one |

Inspect them anytime with `bin/rails routes`.

## The controller

```ruby
# app/controllers/products_controller.rb
class ProductsController < ApplicationController
  def index
    @products = Product.all
  end

  def show
    @product = Product.find(params[:id])
  end

  def create
    @product = Product.new(name: params[:name])
    if @product.save
      redirect_to @product, notice: "Product created."
    else
      render :new, status: :unprocessable_entity
    end
  end
end
```

Key ideas:

- **`params`** holds the request data (route segments, query string, form body).
- **Instance variables** (`@products`) set in the action are visible in the view.
- An action **renders** a view by convention (`index` → `index.html.erb`) or
  **redirects** to another URL with `redirect_to`.
- Each request gets a fresh controller instance - no state leaks between requests.

> **Path helpers:** `resources` also gives you helpers like `products_path` and
> `product_path(@product)`. Use them instead of hard-coded strings so URLs stay
> correct if routes change.

**Next:** rendering HTML with ERB views.
