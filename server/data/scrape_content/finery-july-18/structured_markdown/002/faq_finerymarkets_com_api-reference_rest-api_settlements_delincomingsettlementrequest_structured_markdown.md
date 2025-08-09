Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Settlements](/api-reference/rest-api/settlements)

delIncomingSettlementRequest
==========

Removes a request for incoming settlement

**POST api/delIncomingSettlementRequest**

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

[PreviousaddIncomingSettlementRequest](/api-reference/rest-api/settlements/addincomingsettlementrequest)[NextdelIncomingSettlementCPRequest](/api-reference/rest-api/settlements/delincomingsettlementcprequest)

Last updated 1 year ago