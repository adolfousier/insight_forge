Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

delInstrumentMarkups
==========

Removes markups for instrument for counterparty. For makers and masters only.

**POST api/delInstrumentMarkups**

To delete the default markups set `"instrument": null` or omit the `"instrument"` parameter.

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "counterpartyId": 5,
    "instrument": "BTC-USD",
    "flowDirection": "outgoing"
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

Efx::ClientID

Counteraprty id

instrument

string

Instrument name

flowDirection

string

*Optional*. Flow direction is required for master-master connection only. Possible values: "incoming", "outgoing".

[PreviousaddInstrumentMarkups](/api-reference/rest-api/trading/order-book-and-qs/addinstrumentmarkups)[Nextqs/getAvailableQsProviders](/api-reference/rest-api/trading/order-book-and-qs/qs-getavailableqsproviders)

Last updated 23 days ago