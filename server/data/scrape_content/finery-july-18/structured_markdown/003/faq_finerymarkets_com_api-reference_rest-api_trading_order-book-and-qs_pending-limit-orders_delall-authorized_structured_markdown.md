Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)
5. [Pending limit orders](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders)

delAll (authorized)
==========

Cancels all pending orders for a specified instrument.

**POST pending/delAll**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "clientId": int,
    "instrument": "string" (optional, if not specified then cancels all client pending orders)
}
```

Copy

```
{
    "removed": "int"
}
```

Copy

```
{
    "error": "int"
}
```

[PreviousdelAll](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/delall)[Nextorders](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/orders)

Last updated 4 months ago