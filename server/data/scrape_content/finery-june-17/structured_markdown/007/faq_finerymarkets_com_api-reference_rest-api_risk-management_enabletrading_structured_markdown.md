1. [API Reference](/api-reference)
3. [REST API](/api-reference/rest-api)
5. [Risk Management](/api-reference/rest-api/risk-management)

enableTrading
==========

Enables trading against counterparty

####

[](#post-api-enabletrading)

POST api/enableTrading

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

[PreviousdelCLimit](/api-reference/rest-api/risk-management/delclimit)[NextdisableTrading](/api-reference/rest-api/risk-management/disabletrading)

Last updated 19 days ago