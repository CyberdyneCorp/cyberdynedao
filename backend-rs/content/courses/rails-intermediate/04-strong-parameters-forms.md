# Strong parameters & forms

Web forms send user-controlled data. **Strong parameters** force you to
explicitly list which attributes a controller will accept - blocking
**mass-assignment** attacks where a malicious user sets fields you never
intended (like `admin: true`).

## The pattern

```ruby
class ProductsController < ApplicationController
  def create
    @product = Product.new(product_params)
    if @product.save
      redirect_to @product, notice: "Created."
    else
      render :new, status: :unprocessable_entity
    end
  end

  def update
    @product = Product.find(params[:id])
    if @product.update(product_params)
      redirect_to @product
    else
      render :edit, status: :unprocessable_entity
    end
  end

  private

  # require the :product key, permit only these attributes
  def product_params
    params.require(:product).permit(:name, :price, :published)
  end
end
```

- **`require(:product)`** insists the params contain a `product` hash.
- **`permit(...)`** whitelists the attributes; anything else is silently dropped.

## Building the form with form_with

`form_with` builds a form bound to a model. It knows whether to POST (create) or
PATCH (update) based on whether the record is already saved.

```erb
<%# app/views/products/_form.html.erb %>
<%= form_with model: @product do |form| %>
  <% if @product.errors.any? %>
    <div class="errors">
      <h2><%= pluralize(@product.errors.count, "error") %> stopped this save:</h2>
      <ul>
        <% @product.errors.full_messages.each do |msg| %>
          <li><%= msg %></li>
        <% end %>
      </ul>
    </div>
  <% end %>

  <div>
    <%= form.label :name %>
    <%= form.text_field :name %>
  </div>
  <div>
    <%= form.label :price %>
    <%= form.number_field :price, step: 0.01 %>
  </div>

  <%= form.submit %>
<% end %>
```

This generates fields named `product[name]`, `product[price]`, ... - exactly the
nested structure `params.require(:product).permit(...)` expects.

```mermaid
flowchart LR
  Form["form_with (product[name]=...)"] --> Submit["POST /products"]
  Submit --> Controller["create action"]
  Controller --> SP["product_params (require + permit)"]
  SP --> Save["@product.save"]
```

> **Security default:** strong parameters are mandatory in Rails for a reason -
> never pass raw `params` to `Model.new`. Permit nested attributes explicitly
> too: `permit(:name, tags: [], variant_attributes: [:size, :color])`.

**Next:** views in depth - partials, helpers, and layouts.
