1. [API Reference](/api-reference)
3. [REST API](/api-reference/rest-api)
5. [Risk Management](/api-reference/rest-api/risk-management)

climits
==========

Returns Counterparty limits snapshot

**POST api/climits**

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
[
  {
    "counterpartyId": 5,
    "ownLimit": {
      "grossLimit": 1000000000,
      "asset": "BTC",
      "limitUtilization": 5000000,
      "equity": 300000,
      "markup": 100,
      "tradingDisabled": false,
      "maintenanceMargin": 1000,
      "restrictedTrading": 2000,
      "initialMargin": 3000
    },
    "mutualLimit": {
      "grossLimit": 500000000000,
      "asset": "USD",
      "limitUtilization": 1000000000,
      "equity": -300000,
      "markup": 0,
      "tradingDisabled": true
    }
  },
  {
    "counterpartyId": 10,
    "ownLimit": {
      "grossLimit": 500000000000,
      "asset": "USD",
      "limitUtilization": 0,
      "equity": 0,
      "markup": 0,
      "tradingDisabled": false
    }
  }
]
```

Copy

```
{
    "error": 2
}
```

**Response description**

Field name

Type

Description

Array of CLimits

Array of counterparty limits

**CLimit**

Dict

counterpartyId

Efx::ClientId

Counteraparty Id

ownLimit

LimitData

*Optional.* Own limit data, present only if the own gross limit exists.

mutualLimit

LimitData

*Optional.* Mutual limit data, present only if the counterparty set the gross limit.

**LimitData**

Dict

grossLimit

Efx::Size

Gross limit value.

asset

string

Gross limit currency name.

limitUtilization

Efx::Size

Maintenance margin.
In % multiplied by 1e4.

equity

Efx::Size

Equity.

markup

int32

Markup. Always 0 for taker.

tradingDisabled

bool

True if trading disabled by client.

maintenanceMargin

int32

*Optional.* Maintenance margin.
In % multiplied by 1e4.

restrictedTrading

int32

*Optional.* Restricted trading level.
In % multiplied by 1e4.

initialMargin

int32

*Optional.* Initial margin.
In % multiplied by 1e4.

[PreviousRisk Management](/api-reference/rest-api/risk-management)[NextsetCLimit](/api-reference/rest-api/risk-management/setclimit)

Last updated 1 month ago