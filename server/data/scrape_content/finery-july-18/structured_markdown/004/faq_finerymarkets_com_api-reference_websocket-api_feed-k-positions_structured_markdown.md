Copy

1. [API Reference](/api-reference)
2. [Websocket API](/api-reference/websocket-api)

Feed 'K' - Positions
==========

Positions Feed

**Requests**

Subscribe

[](#tab-subscribe)

Unsubscribe

[](#tab-unsubscribe)

Copy

```
{"event": "bind", "feed": "K", "feedId": "EUR"}
```

Use `currency name`or `currency id` as `feedId` value to subscribe to positions in particular currency. If `feedId` field is absent, no filter is applied.

Copy

```
{"event": "unbind", "feed": "K"}
```

**Feed handling**

Definitions

[](#tab-definitions)

Possible updates

[](#tab-possible-updates)

Copy

```
position = [
  0: currencyName (string)
  1: value (Efx::Size)
  2: counterpartyId (Efx::ClientId)
  3: maxReachablePosition (Efx::Size)
  4: minReachablePosition (Efx::Size)
]
```

Copy

```
// snapshot
['K', feed_id, 'S', [position]]

// new position
['K', feed_id, '+', position]

// update position
['K', feed_id, 'M', position]

// del position
['K', feed_id, '-', position]

// failed to subscribe
['K', feed_id, 'Z', 2]

// unsubscribed
['K', feed_id, 'U', 0]
```

`feed_id` is copied from subscription request and 0 if not provided

[PreviousFeed 'N' - Settlement transactions](/api-reference/websocket-api/feed-n-settlement-transactions)[NextFeed 'O' - Orders](/api-reference/websocket-api/feed-o-orders)

Last updated 3 months ago