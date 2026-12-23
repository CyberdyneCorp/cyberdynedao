# Building a JSON API

Rails makes a great backend for mobile apps and SPAs. Generate a slim,
**API-only** app that drops views and browser middleware:

```bash
rails new storefront --api
```

An API-only `ApplicationController` inherits from `ActionController::API` - no
cookies, no flash, no view layer, just the bits an API needs.

## A JSON controller

```ruby
# app/controllers/api/v1/products_controller.rb
module Api
  module V1
    class ProductsController < ApplicationController
      def index
        products = Product.published.order(:name)
        render json: products
      end

      def show
        product = Product.find(params[:id])
        render json: product
      end

      def create
        product = Product.new(product_params)
        if product.save
          render json: product, status: :created, location: api_v1_product_url(product)
        else
          render json: { errors: product.errors.full_messages },
                 status: :unprocessable_entity
        end
      end

      private

      def product_params
        params.require(:product).permit(:name, :price, :published)
      end
    end
  end
end
```

Namespace the routes to keep versions tidy:

```ruby
# config/routes.rb
namespace :api do
  namespace :v1 do
    resources :products
  end
end
```

## Shaping the JSON with jbuilder

`render json: product` calls `to_json`. For control over the exact shape, use
**jbuilder** (a view template for JSON) or a serializer:

```ruby
# app/views/api/v1/products/show.json.jbuilder
json.id     @product.id
json.name   @product.name
json.price  @product.price.to_f
json.reviews @product.reviews do |review|
  json.rating review.rating
  json.body   review.body
end
```

```mermaid
flowchart LR
  Client["API client / SPA"] --> Route["api/v1/products"]
  Route --> Ctrl["Api::V1::ProductsController"]
  Ctrl --> Model["Product (Active Record)"]
  Ctrl --> JSON["jbuilder / serializer"]
  JSON --> Client
```

> **Version from day one.** Namespacing under `/api/v1` lets you ship a `v2`
> later without breaking existing clients. Return proper status codes
> (`:created`, `:unprocessable_entity`, `:not_found`) - clients rely on them far
> more than on the response body.

**Next:** doing slow work off the request - background jobs.
