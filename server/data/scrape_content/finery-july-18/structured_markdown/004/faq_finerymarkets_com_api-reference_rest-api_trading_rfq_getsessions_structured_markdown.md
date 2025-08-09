Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [RFQ](/api-reference/rest-api/trading/rfq)

getSessions
==========

**POST /rfq/getSessions** - get info about RFQs

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
Headers:
{
EFX-Key: string
EFX-Sign: string
}
Body (params are optional):
{
    "pageSize": int,
    "pageNumber": int,
    "from": int(timestamp),
    "to": int(timestamp),
    "instruments": string[],
    "counterpartyIds": int[],
    "statuses": string[]
}
```

Copy

```
{
    'content': [
        {
            "id": int,
            "counterpartyId": int,
            "counterpartyName": string,
            "instrumentName": string,
            "side": string ("BUY"/"SELL"),
            "price": int,
            "size": int,
            "status": string ("CREATED", "COMMITTED", "CANCELED", "EXPIRED"),
            "date": int(timestamp),
            "tradeId": int
        }
        ...
        ],
    "totalElements": int,
    "totalPages": int,
    "size": int,
    "number": int
}
```

Copy

```
{
'error': string
}
```

[PreviousgetProviders](/api-reference/rest-api/trading/rfq/getproviders)[NextSettlements](/api-reference/rest-api/settlements)

Last updated 11 months ago