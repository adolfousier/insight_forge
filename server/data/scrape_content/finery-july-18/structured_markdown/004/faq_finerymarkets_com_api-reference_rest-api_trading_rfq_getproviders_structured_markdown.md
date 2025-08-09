Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [RFQ](/api-reference/rest-api/trading/rfq)

getProviders
==========

**POST /api/rfq/getProviders** - get info about available RFQ providers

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
{}
```

Copy

```
{
'providers': [
  {
    'id': int,
    'clientId': string,
    'clientName': string,
    'adapterType': string(enum),
    'instruments': string[]
  }
]
}
```

Copy

```
{
'error': int,
'errors': string
}
```

[PrevioussetUserSettings (authorized)](/api-reference/rest-api/trading/rfq/setusersettings-authorized)[NextgetSessions](/api-reference/rest-api/trading/rfq/getsessions)

Last updated 11 months ago