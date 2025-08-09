Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

add (authorized)
==========

Places an order on behalf of a client. Only for masters

**POST authorized/add**

Method works similar to the `api/add` with two additional fields:

• clientId: The ID of the client for whom the order is placed.
• liquidation: Optional boolean flag to indicate if the trade is a liquidation (default is false).

Please note, that authorized QS orders are not available yet. QS-related fields will be ignored.

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "instrument": "BTC-USD",
    "clientOrderId": 123456789,
    "price": 999900000000,
    "size": 10000000,
    "side": "bid",
    "type": "limitIOC",
    "clientId": 5,
    "liquidation": true
}
```

Copy

```
{
    "id": 1245,
    "remainingSize": 8000000,
    "clientOrderId": 123456789,
    "cancelReason": 2,
    "deals": [
        {
            "counterpartyId": 42,
            "id": 23,
            "price": 999900000000,
            "size": 2000000,
            "volume": 19998000000,
            "delta": 0
        }
    ]
}
```

Copy

```
{
    "error": 2
}
```

[Previousadd](/api-reference/rest-api/trading/order-book-and-qs/add)[NextPending limit orders](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders)

Last updated 1 month ago