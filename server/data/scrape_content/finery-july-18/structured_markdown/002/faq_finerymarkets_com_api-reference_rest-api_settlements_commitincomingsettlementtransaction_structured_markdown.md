Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Settlements](/api-reference/rest-api/settlements)

commitIncomingSettlementTransaction
==========

Commits incoming settlement transaction

The method applies to transactions that are sent to you (not to those that were created but not sent). Please ensure that the 'Sent at' field contains a timestamp.

**POST api/commitIncomingSettlementTransaction**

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

[PrevioussendSettlementTransaction](/api-reference/rest-api/settlements/sendsettlementtransaction)[NextdelSettlementTransaction](/api-reference/rest-api/settlements/delsettlementtransaction)

Last updated 11 months ago