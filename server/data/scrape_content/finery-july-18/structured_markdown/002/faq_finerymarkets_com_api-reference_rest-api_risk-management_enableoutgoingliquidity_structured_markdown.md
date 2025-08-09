Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

enableOutgoingLiquidity
==========

For masters enables outgoing liquidity to counterparty master.

####

[](#post-api-enableoutgoingliquidity)

POST api/enableOutgoingLiquidity

 ####

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad Requets

[](#tab-id-400-bad-requets)

Copy

```
{
    "counterpartyId": 4,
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

####

[](#request-parameters)

Request parameters

 ####

Field name

Type

Description

counterpartyId

Efx::ClientId

Counterparty Id

[PreviousdisableIncomingLiquidity](/api-reference/rest-api/risk-management/disableincomingliquidity)[NextdisableOutgoingLiquidity](/api-reference/rest-api/risk-management/disableoutgoingliquidity)

Last updated 22 days ago