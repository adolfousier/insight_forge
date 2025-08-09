1. [API Reference](/api-reference)
3. [REST API](/api-reference/rest-api)
5. [Trading](/api-reference/rest-api/trading)
7. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)
9. [Pending limit orders](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders)

delAll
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
    "instrument": "string"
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

[Previousdel (authorized)](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/del-authorized)[NextdelAll (authorized)](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/delall-authorized)

Last updated 4 months ago