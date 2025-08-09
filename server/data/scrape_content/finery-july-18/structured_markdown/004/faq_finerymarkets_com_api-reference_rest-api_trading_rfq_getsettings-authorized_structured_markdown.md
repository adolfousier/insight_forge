Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [RFQ](/api-reference/rest-api/trading/rfq)

getSettings (authorized)
==========

**POST /api/rfq/authorized/getSettings**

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
'clientId': int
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

[PreviousgetSettings](/api-reference/rest-api/trading/rfq/getsettings)[NextgetUserSettings (authorized)](/api-reference/rest-api/trading/rfq/getusersettings-authorized)

Last updated 4 months ago