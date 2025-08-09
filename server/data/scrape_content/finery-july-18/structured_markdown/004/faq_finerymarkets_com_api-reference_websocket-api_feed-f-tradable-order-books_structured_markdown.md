Copy

1. [API Reference](/api-reference)
2. [Websocket API](/api-reference/websocket-api)

Feed 'F' - Tradable order books
==========

Tradable book feed, returns only first 25 book levels

**Requests**

Subscribe

[](#tab-subscribe)

Unsubscribe

[](#tab-unsubscribe)

**For takers:**

Copy

```
{"event": "bind", "feed": "F", "feedId": "BTC-EUR"}
```

Use`instrument name` as `"feedId"` value to subscribe on instrument book

**For masters:**

Copy

```
{"event": "bind", "feed": "F", "feedId": {"instrument": "BTC-EUR", "clientId": 5}}
```

Use `instrument` and `clientId` as `"feedId"` value to subscribe on client's instrument book

**For takers:**

Copy

```
{"event": "unbind", "feed": "F", "feedId": "BTC-EUR"}
```

**For masters:**

Copy

```
{"event": "unbind", "feed": "F", "feedId": {"instrument": "BTC-EUR", "clientId": 5}}
```

**Feed handling is the same as for Feed 'B'**

[Feed 'B' - Global order books](/api-reference/websocket-api/feed-b-global-order-books)

[PreviousFeed 'B' - Global order books](/api-reference/websocket-api/feed-b-global-order-books)[NextFeed 'R' - Settlement requests](/api-reference/websocket-api/feed-r-settlement-requests)

Last updated 9 months ago