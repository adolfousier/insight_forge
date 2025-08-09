Copy

1. [API Reference](/api-reference)
2. [Websocket API](/api-reference/websocket-api)

Feed 'B' - Global order books
==========

Global book feed, returns only first 25 book levels

**Requests**

Subscribe

[](#tab-subscribe)

Unsubscribe

[](#tab-unsubscribe)

Copy

```
{"event": "bind", "feed": "B", "feedId": "BTC-EUR"}
```

Use`instrument name` as `"feedId"` value to subscribe on instrument book

Copy

```
{"event": "unbind", "feed": "B", "feedId": "BTC-USD"}
```

**Feed handling**

Definitions

[](#tab-definitions)

Possible updates

[](#tab-possible-updates)

Feed update example

[](#tab-feed-update-example)

Copy

```
bookLevel = [
  0: price (Efx::Price)
  1: size (Efx::Size)
]
```

Global book feed sends full snapshot updates.

For a detailed book description

[book](/api-reference/rest-api/trading/order-book-and-qs/book)

Copy

```
// snapshot
['B', feed_id, 'S', [
  array of bid bookLevel,
  array of ask boolLevel
]]

// failed to subscribe
['B', feed_id, 'Z', 2]

// unsubscribed
['B', feed_id, 'U', 0]
```

Copy

```
applyToSnapshot(prevSnapshot, feed, action, data) {
    switch (feed) {
        case 'B': {
            switch (action) {
                case 'S': {
                    return [[...data[0]], [...data[1]]]
                }
            }
            break
        }
    }
    return prevSnapshot
}
```

[PreviousFeed 'L' - Counterparty limits](/api-reference/websocket-api/feed-l-counterparty-limits)[NextFeed 'F' - Tradable order books](/api-reference/websocket-api/feed-f-tradable-order-books)

Last updated 23 days ago