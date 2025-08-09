Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

addInstrumentMarkups
==========

Sets markups for instruments per counterparty. Reserved for market makers and masters only.

**POST api/addInstrumentMarkups**

The markup is applied to your raw prices and widens the spread. Set the markup in % multiplied by 1e4. The permitted range is from -100000 to 100000 (from 10% to -10%).

Instrument markup must be set for both sides. If the markup is not set for the instrument, the default counterparty markup will be used. To set the default markup, set `"instrument": null` or omit the `"instrument"` parameter.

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
    "bidMarkup": 1000,
    "askMarkup": 2000,
    "flowDirection": "incoming"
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

optional\<string\>

Instrument name or *null* for default markup.

bidMarkup

int

Bid markup value will be applied to bid orders of outgoing flow.

askMarkup

int

Ask markup value will be applied to ask orders of outgoing flow.

flowDirection

string

*Optional*. Flow direction is required for master-master connection only. Possible values: "incoming", "outgoing".

[PreviousinstrumentMarkups](/api-reference/rest-api/trading/order-book-and-qs/instrumentmarkups)[NextdelInstrumentMarkups](/api-reference/rest-api/trading/order-book-and-qs/delinstrumentmarkups)

Last updated 23 days ago