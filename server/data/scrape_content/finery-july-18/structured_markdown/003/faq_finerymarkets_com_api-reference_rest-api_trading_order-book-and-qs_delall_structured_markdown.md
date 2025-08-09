Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

delAll
==========

Cancels all client orders or all client orders for instrument if specified

/delAll method makes sense only for makers, since taker's orders are processed immediately and a server does not store them.

**POST api/delAll**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "instrument": "BTC-USD"
}
```

Copy

```
{
    "removed": 15
}
```

Copy

```
{
    "error": 2
}
```

**Request parameters**

Field name

Type

Description

instrument

string

*Optional*. Instrument filter

**Response description**

Filed name

Type

Description

removed

unsigned int32

Number of cancelled orders

[Previousdel](/api-reference/rest-api/trading/order-book-and-qs/del)[Nextbook](/api-reference/rest-api/trading/order-book-and-qs/book)

Last updated 1 year ago