Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

del
==========

Cancels an order

/del method makes sense only for makers, since taker's orders are processed immediately and a server does not store them.

Please note that it is not possible to specify `orderId` *and* `clientOrderId` simultaneously.

**POST api/del**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "orderId": 1235
}
```

Copy

```
{
    "id": 1235,
    "remainingSize": 8000000
}
```

Copy

```
{
    "error": 2
}
```

**Request parameters**

Filed name

Type

Description

orderId

Efx::OrderId

Id of order to delete (either this or `clientOrderId` should be specified)

clientOrderId

Efx::ClientOrderId

Client Id of order to delete (either this or `orderId` should be specified)

**Response description**

Field name

Type

Description

id

Efx::OrderId

Order Id

remainingSize

Efx::Size

Remaining Order size on removal

[Previousmod](/api-reference/rest-api/trading/order-book-and-qs/mod)[NextdelAll](/api-reference/rest-api/trading/order-book-and-qs/delall)

Last updated 1 year ago