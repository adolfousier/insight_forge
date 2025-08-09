Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)
5. [Pending limit orders](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders)

add (pending limit order) (authorized)
==========

Places a pending limit order at a specified price. A master can define either the order size or the volume

**POST pending/authorized/add**

Method works similar to the `api/add`

Please note, that authorized pending QS orders are not available yet. QS-related fields will be ignored.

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
    "instrument": "string",
    "clientOrderId": "int",
    "price": "int",
    "size": "int",
    "volume": "int",
    "side": "string" // "ask" or "bid" (case-insensitive)
}
```

Copy

```
{
    "id": "int",
    "clientOrderId": "int",
    "cancelReason": "int"
}
```

Copy

```
{
    "error": "int"
}
```

**Response description**

• **Cancel Reason:** Specifies why an order was canceled (e.g., user action, system failure).

[Previousadd (pending limit order)](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/add-pending-limit-order)[Nextdel](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/del)

Last updated 1 month ago