Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

setCAssetLimit
==========

Sets or modifies a counterparty asset limit

**POST api/setCAssetLimit**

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
    "asset": "EUR",
    "grossLimit": 15000000000000,
    "limitCurrency": "USD"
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

counterpartyId

Efx::ClientId

Counterparty Id

asset

string

Asset for which the limit is set

grossLimit

Efx::Size

Gross limit size

limitCurrency

string

Limit value currency

[PreviouscAssetLimits](/api-reference/rest-api/risk-management/cassetlimits)[NextdelCAssetLimit](/api-reference/rest-api/risk-management/delcassetlimit)

Last updated 9 months ago