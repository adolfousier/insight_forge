Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [RFQ](/api-reference/rest-api/trading/rfq)

setUserSettings (authorized)
==========

Set info about sub-account RFQ settings for user

**POST /api/rfq/authorized/setUserSettings**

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
"clientId": int,
"favoriteInstruments": string[]
}
```

Copy

```
{}
```

Copy

```
{
"error": int,
"errors": string
}
```

[PreviousgetUserSettings (authorized)](/api-reference/rest-api/trading/rfq/getusersettings-authorized)[NextgetProviders](/api-reference/rest-api/trading/rfq/getproviders)

Last updated 4 months ago