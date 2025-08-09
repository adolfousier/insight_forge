Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Settlements](/api-reference/rest-api/settlements)

sendSettlementTransaction
==========

Indicates that settlement transaction has been sent

**POST api/sendSettlementTransaction**

**POST api/sendOutgoingSettlementTransaction (synonim)**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "transactionId": 123456789,
    "txId": "1A2B3C1A2B3C1A2B3C1A2B3C1A2B3C1A2B3C1A2B3C",
    "fee": 100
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

txId

string

Transaction's external id (for example blockchain txId)

fee

Efx::Size

*Optional*. Network fee. The amount that the recipient will receive to their wallet or custodian account will be smaller than the one you have specified as transaction amount by network fee.

If a transaction has been created by the master accouint for it's subaccount, this transaction will be commited automatically.

[PreviousaddIncomingSettlementTransaction](/api-reference/rest-api/settlements/addincomingsettlementtransaction)[NextcommitIncomingSettlementTransaction](/api-reference/rest-api/settlements/commitincomingsettlementtransaction)

Last updated 1 year ago