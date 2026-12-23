# Hotwire: Turbo & Stimulus for realtime

**Hotwire** is Rails' default approach to rich, fast UIs without a heavy
JavaScript framework. It ships HTML over the wire instead of JSON. Three parts:
**Turbo Drive**, **Turbo Frames**, **Turbo Streams**, plus **Stimulus** for the
sprinkles of JS you still need.

## Turbo Frames: independent page regions

Wrap part of a page in a frame and links/forms inside it update *only* that
region:

```erb
<%# app/views/products/show.html.erb %>
<%= turbo_frame_tag "inventory" do %>
  <p>In stock: <%= @product.stock %></p>
  <%= link_to "Refresh", product_path(@product) %>
<% end %>
```

## Turbo Streams: server-pushed DOM updates

A controller can respond with **Turbo Stream** actions that append, replace, or
remove DOM nodes - perfect for realtime over **Action Cable** (WebSockets).

```ruby
# app/models/comment.rb
class Comment < ApplicationRecord
  belongs_to :post
  # broadcast to everyone subscribed to this post's stream
  after_create_commit { broadcast_append_to post, target: "comments" }
end
```

```erb
<%# subscribe the page to the stream %>
<%= turbo_stream_from @post %>

<div id="comments">
  <%= render @post.comments %>
</div>
```

Now when *any* user adds a comment, every viewer's `#comments` list gets the new
node appended over a WebSocket - no page reload, no custom JS.

```mermaid
flowchart LR
  User1["User A submits comment"] --> Save["Comment.create"]
  Save --> Broadcast["after_create_commit → broadcast_append_to"]
  Broadcast --> Cable["Action Cable (WebSocket)"]
  Cable --> User1b["User A browser"]
  Cable --> User2["User B browser"]
```

## Stimulus: modest JavaScript

For client-side behaviour, **Stimulus** connects small controllers to your HTML
via `data-` attributes:

```javascript
// app/javascript/controllers/toggle_controller.js
import { Controller } from "@hotwired/stimulus"

export default class extends Controller {
  static targets = ["content"]

  toggle() {
    this.contentTarget.classList.toggle("hidden")
  }
}
```

```erb
<div data-controller="toggle">
  <button data-action="click->toggle#toggle">Details</button>
  <div data-toggle-target="content" class="hidden">...</div>
</div>
```

> **Reach for JSON only when you need it.** For server-rendered Rails apps,
> Turbo gives you SPA-like speed with plain controllers and ERB. Keep Stimulus
> controllers tiny and behavioural; if you're rebuilding lots of state in JS,
> that's a signal you actually want an API + frontend framework instead.

**Next:** making it fast - performance and caching.
