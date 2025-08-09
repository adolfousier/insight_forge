Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Settlements](/api-reference/rest-api/settlements)

addOutgoingSettlementTransaction
==========

Adds outgoing settlement transaction

**POST api/addOutgoingSettlementTransaction**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "counterpartyId": 4,
    "currency": "USD",
    "amount": 100000000000,
    "comment": "I am going to send $1000 transaction",
    "fee": 10000,
    "network": "SWIFT"
}
```

Copy

```
{
    "settlementTransactionId": 123456789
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

counterpartyId

Efx::ClientId

Counterparty Id

currency

string

Currency name

amount

Efx::Size

Amount

comment

string

Comment

fee

Efx::Size

*Optional*. Network fee. The amount that the recipient will receive to their wallet or custodian account will be smaller than the one you have specified as transaction amount by network fee.

network

string

*Optional*. Network name

[PreviousdelIncomingSettlementCPRequest](/api-reference/rest-api/settlements/delincomingsettlementcprequest)[NextaddIncomingSettlementTransaction](/api-reference/rest-api/settlements/addincomingsettlementtransaction)

Last updated 1 year ago