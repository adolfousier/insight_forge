Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)
5. [Pending limit orders](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders)

orders
==========

Retrieves details of pending limit orders

**POST pending/orders**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "pageSize": "int",
    "pageNumber": "int",
    "from": "int (timestamp)",
    "to": "int (timestamp)",
    "instruments": ["string"],
    "statuses": ["string"],
    "side": "string" // "bid" or "ask" (case-insensitive)
}
```

Copy

```
{
    "id": "int",
    "clientId": "int",
    "instrument": "string",
    "status": "string",
    "createdAt": "int (timestamp)",
    "size": "int (optional)",
    "volume": "int (optional)",
    "remainingVolumeOrSize": "int"
}
```

Copy

```
{
    "error": "int"
}
```

**Response description**

• **Statuses:** PENDING, COMPLETED, or CANCELED

[PreviousdelAll (authorized)](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/delall-authorized)[Nextorders (authorized)](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/orders-authorized)

Last updated 5 months ago