Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

instrumentsWhitelist
==========

Returns whitelisted instruments

**POST api/instrumentsWhitelist**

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
    "enabled": bool,
    "instruments": [string, ...]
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

**Response description**

Field name

Type

Description

enabled

bool

True if instruments whitelist is enabled.

instruments

Array of string

The array of the whitelisted instruments.

[PreviousdisableInstrumentsWhitelist](/api-reference/rest-api/risk-management/disableinstrumentswhitelist)[NextNon-deliverable Trading](/api-reference/rest-api/non-deliverable-trading)

Last updated 1 year ago