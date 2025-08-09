Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

setInstrumentsWhitelist
==========

Sets global instruments whitelist. Only whitelisted instruments are allowed for trading.

Instruments whitelist must be enabled before. See [api/enableInstrumentsWhitelist](/api-reference/rest-api/risk-management/enableinstrumentswhitelist)

When a Master adds an instrument whitelist, it automatically applies to sub-accounts as well

**POST api/setInstrumentsWhitelist**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
 "instruments": ["BTC-USD", "ETH-USD"] // array of allowed instruments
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

instruments

Array\<string\>

Array of allowed instruments.

[PreviousenableInstrumentsWhitelist](/api-reference/rest-api/risk-management/enableinstrumentswhitelist)[NextdisableInstrumentsWhitelist](/api-reference/rest-api/risk-management/disableinstrumentswhitelist)

Last updated 1 year ago