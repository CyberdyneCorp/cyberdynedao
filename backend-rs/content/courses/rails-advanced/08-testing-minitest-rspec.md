# Testing: Minitest & RSpec

Rails takes testing seriously. It ships with **Minitest** built in; many teams
prefer **RSpec**. Both test the same layers - models, controllers/requests,
systems (end-to-end in a browser).

## Minitest (the default)

Tests live under `test/`; fixtures provide sample data.

```ruby
# test/models/product_test.rb
require "test_helper"

class ProductTest < ActiveSupport::TestCase
  test "is invalid without a name" do
    product = Product.new(price: 1)
    assert_not product.valid?
    assert_includes product.errors[:name], "can't be blank"
  end

  test "published scope returns only published products" do
    assert_equal [products(:widget)], Product.published.to_a
  end
end
```

```yaml
# test/fixtures/products.yml
widget:
  name: Widget
  price: 9.99
  published: true
```

Run the suite:

```bash
bin/rails test                 # all tests
bin/rails test test/models     # one directory
```

## RSpec + factories

```ruby
# Gemfile
group :development, :test do
  gem "rspec-rails"
  gem "factory_bot_rails"
end
```

```ruby
# spec/models/product_spec.rb
require "rails_helper"

RSpec.describe Product, type: :model do
  it "is invalid without a name" do
    product = build(:product, name: nil)
    expect(product).not_to be_valid
    expect(product.errors[:name]).to include("can't be blank")
  end
end
```

```ruby
# spec/factories/products.rb — factories beat fixtures for flexibility
FactoryBot.define do
  factory :product do
    sequence(:name) { |n| "Product #{n}" }
    price { 9.99 }
    published { true }
  end
end
```

## Request and system specs

```ruby
# A request spec hits the full controller stack
RSpec.describe "Products API", type: :request do
  it "returns published products as JSON" do
    create(:product, name: "Widget")
    get "/api/v1/products"
    expect(response).to have_http_status(:ok)
    expect(response.parsed_body.first["name"]).to eq("Widget")
  end
end
```

```mermaid
flowchart TD
  Unit["model specs (fast, isolated)"] --> Req["request specs (controller + routes)"]
  Req --> Sys["system specs (real browser, slow)"]
  Sys --> CI["CI: run on every push"]
```

> **Fixtures vs. factories:** fixtures are fast but rigid; **factories**
> (`build` doesn't hit the DB, `create` does) make intent clear and let each test
> set up exactly the data it needs. Either way, lean on fast model/request tests
> and reserve slow system tests for critical user flows.

**Next:** getting it live - deployment and security.
