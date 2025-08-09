Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

delCAssetLimit
==========

Deletes counterparty asset limit

**POST api/delCAssetLimit**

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
    "asset": "EUR"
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

String

Currecny name

[PrevioussetCAssetLimit](/api-reference/rest-api/risk-management/setcassetlimit)[NextcShortSalesBan](/api-reference/rest-api/risk-management/cshortsalesban)

Last updated 1 year ago