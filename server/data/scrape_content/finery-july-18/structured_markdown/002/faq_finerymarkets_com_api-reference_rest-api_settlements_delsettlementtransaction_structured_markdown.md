Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Settlements](/api-reference/rest-api/settlements)

delSettlementTransaction
==========

Deletes settlement transaction

**POST api/delSettlementTransaction**

**POST api/delOutgoingSettlementTransaction (synonim)**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "transactionId": 123456789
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

transactionId

Efx::OrderId

Transaction's order id

[PreviouscommitIncomingSettlementTransaction](/api-reference/rest-api/settlements/commitincomingsettlementtransaction)[NextRisk Management](/api-reference/rest-api/risk-management)

Last updated 1 year ago