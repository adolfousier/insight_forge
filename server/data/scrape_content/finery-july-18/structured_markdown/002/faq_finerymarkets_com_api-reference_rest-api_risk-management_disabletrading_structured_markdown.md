Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

disableTrading
==========

Disables trading against counterparty. Disables both incoming and outgoing liquidity flows between two masters.

####

[](#post-api-disabletrading)

POST api/disableTrading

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

[PreviousenableTrading](/api-reference/rest-api/risk-management/enabletrading)[NextenableIncomingLiquidity](/api-reference/rest-api/risk-management/enableincomingliquidity)

Last updated 22 days ago