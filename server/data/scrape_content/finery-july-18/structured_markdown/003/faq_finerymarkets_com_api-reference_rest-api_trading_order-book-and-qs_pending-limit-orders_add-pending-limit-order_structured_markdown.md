Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)
5. [Pending limit orders](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders)

add (pending limit order)
==========

Places a pending limit order at a specified price. The taker can define either the order size or the volume

**POST pending/add**

Method works similar to the `api/add`

Please note, that pending QS orders are not available yet. QS-related fields will be ignored.

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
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

[PreviousPending limit orders](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders)[Nextadd (pending limit order) (authorized)](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/add-pending-limit-order-authorized)

Last updated 1 month ago