Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

delCLimit
==========

Deletes counterparty limit

**POST api/delCLimit**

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

[PrevioussetCLimit](/api-reference/rest-api/risk-management/setclimit)[NextenableTrading](/api-reference/rest-api/risk-management/enabletrading)

Last updated 1 month ago