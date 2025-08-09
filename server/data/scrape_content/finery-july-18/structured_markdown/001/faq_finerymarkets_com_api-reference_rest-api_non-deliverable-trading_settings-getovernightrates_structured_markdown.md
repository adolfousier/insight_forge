Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Non-deliverable Trading](/api-reference/rest-api/non-deliverable-trading)

settings/getOvernightRates
==========

Returns snapshot of overnight rates.

Overnight rates are set by makers and masters for trading assets. There are 2 types of overnight rates: positive and negative, each is set in percent per annum (%APR).

The system will decrease counterparty's/sub-account's negative positions every day by a calculated amount if a maker/master sets non-zero negative rates. If positive rates are set, positive positions will increase. A maker/master can set an individual rate for a counterparty/sub-account per asset.

Once rates are set, a system executes settlement orders to change positions at 00:00 UTC on a daily basis from the next day.

**POST api/settings/get\_overnight\_rates**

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

Response sample. Rates are in int32 format and rate=100 = 1 bps = 0.01%

Copy

```
[
  {
    "currency": "BTC",
    "counterparty": 2,
    "name": "FineryMarkets"
    "negativeRate": 100000, // negative rate value
    "positiveRate": 0 // positive rate value
  },
  ...
]
```

Copy

```
{
    "error": 9
}
```

**Response description (for makers, takers)**

Field name

Type

Description

Array of rates

Array of overnight rates by asset and counterparty

**Rate**

JSON

currency

string

Currency name

counterparty

ClientId

Counterparty id

name

string

Counterparty name

negativeRate

unsigned int32

Negative rate,
min value=100=1 bps = 0.01%

positiveRate

unsigned int32

Positive rate,
min value=100=1 bps = 0.01%

**Response description (for masters)**

Field name

Type

Description

**own**

Array of OwnOvernightRates

rate

Array of items

With the same structure as for makers, takers (above)

**against**

Array of AgainstOvernightRates

rate

Array of items

With the same structure as for makers, takers (above)

[PreviousNon-deliverable Trading](/api-reference/rest-api/non-deliverable-trading)[Nextsettings/setOvernightRates](/api-reference/rest-api/non-deliverable-trading/settings-setovernightrates)

Last updated 1 year ago