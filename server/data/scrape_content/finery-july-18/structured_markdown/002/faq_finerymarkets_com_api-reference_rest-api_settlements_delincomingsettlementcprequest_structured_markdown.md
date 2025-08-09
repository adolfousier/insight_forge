Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Settlements](/api-reference/rest-api/settlements)

delIncomingSettlementCPRequest
==========

Deprecated. delIncomingSettlementRequest should be used instead

**POST api/delIncomingSettlementCPRequest**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "requestId": 123456
}
```

Copy

```
{
    "error": 0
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

requestId

unsigned int64

Request id

[PreviousdelIncomingSettlementRequest](/api-reference/rest-api/settlements/delincomingsettlementrequest)[NextaddOutgoingSettlementTransaction](/api-reference/rest-api/settlements/addoutgoingsettlementtransaction)

Last updated 1 year ago