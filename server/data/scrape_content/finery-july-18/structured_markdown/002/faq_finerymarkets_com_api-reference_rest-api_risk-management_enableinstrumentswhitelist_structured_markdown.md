Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

enableInstrumentsWhitelist
==========

Enables instruments whitelisting

If the whitelist method is empty, no instruments are allowed for trading

**POST api/enableInstrumentsWhitelist**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{}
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

No parameters.

[PreviousdelShortSalesBan](/api-reference/rest-api/risk-management/delshortsalesban)[NextsetInstrumentsWhitelist](/api-reference/rest-api/risk-management/setinstrumentswhitelist)

Last updated 1 year ago