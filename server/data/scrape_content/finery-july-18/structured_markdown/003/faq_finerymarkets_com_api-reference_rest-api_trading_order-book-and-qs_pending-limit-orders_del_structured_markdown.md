Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)
5. [Pending limit orders](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders)

del
==========

Cancels a specific pending order

**POST pending/del**

Method is similar to the `api/del`

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "orderId": "int",
    "clientOrderId": "int"
}
```

Copy

```
{
    "id": "int",
    "remainingSize": "int"
}
```

Copy

```
{
    "error": "int"
}
```

[Previousadd (pending limit order) (authorized)](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/add-pending-limit-order-authorized)[Nextdel (authorized)](/api-reference/rest-api/trading/order-book-and-qs/pending-limit-orders/del-authorized)

Last updated 5 months ago