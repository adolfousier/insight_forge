Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [RFQ](/api-reference/rest-api/trading/rfq)

getSettings
==========

**POST /api/rfq/getSettings**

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
Body:
{
}
```

Copy

```
{
'clientId': int,
'tradingEnabled': boolean,
'viewingEnabled': boolean
}
```

Copy

```
{
'error': int,
'errors': string
}
```

[PreviousRFQ](/api-reference/rest-api/trading/rfq)[NextgetSettings (authorized)](/api-reference/rest-api/trading/rfq/getsettings-authorized)

Last updated 4 months ago