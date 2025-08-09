1. [API Reference](/api-reference)
3. [REST API](/api-reference/rest-api)
5. [Trading](/api-reference/rest-api/trading)
7. [RFQ](/api-reference/rest-api/trading/rfq)

getUserSettings (authorized)
==========

Get info about sub-account RFQ settings for user

**POST /api/rfq/authorized/getUserSettings**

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
"clientId": int
}
```

Copy

```
{
"favoriteInstruments" : string[]
}
```

Copy

```
{
"error": int,
"errors": string
}
```

[PreviousgetSettings (authorized)](/api-reference/rest-api/trading/rfq/getsettings-authorized)[NextsetUserSettings (authorized)](/api-reference/rest-api/trading/rfq/setusersettings-authorized)

Last updated 3 months ago