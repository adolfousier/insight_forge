1. [API Reference](/api-reference)
3. [REST API](/api-reference/rest-api)
5. [Trading](/api-reference/rest-api/trading)
7. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

delInstrumentMarkups
==========

Removed markups for instrument for counterparty. For makers and masters only.

**POST api/delInstrumentMarkups**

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
    "instrument": "BTC-USD"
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

[PreviousaddInstrumentMarkups](/api-reference/rest-api/trading/order-book-and-qs/addinstrumentmarkups)[Nextqs/getAvailableQsProviders](/api-reference/rest-api/trading/order-book-and-qs/qs-getavailableqsproviders)

Last updated 9 months ago