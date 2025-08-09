Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

enableIncomingLiquidity
==========

For masters enables incoming liquidity from counterparty master.

####

[](#post-api-enableincomingliquidity)

POST api/enableIncomingLiquidity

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

[PreviousdisableTrading](/api-reference/rest-api/risk-management/disabletrading)[NextdisableIncomingLiquidity](/api-reference/rest-api/risk-management/disableincomingliquidity)

Last updated 22 days ago