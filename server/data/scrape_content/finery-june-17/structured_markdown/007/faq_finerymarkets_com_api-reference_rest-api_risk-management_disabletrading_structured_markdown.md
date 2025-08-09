1. [API Reference](/api-reference)
3. [REST API](/api-reference/rest-api)
5. [Risk Management](/api-reference/rest-api/risk-management)

disableTrading
==========

Disables trading against counterparty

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

[PreviousenableTrading](/api-reference/rest-api/risk-management/enabletrading)[NextcAssetLimits](/api-reference/rest-api/risk-management/cassetlimits)

Last updated 1 year ago