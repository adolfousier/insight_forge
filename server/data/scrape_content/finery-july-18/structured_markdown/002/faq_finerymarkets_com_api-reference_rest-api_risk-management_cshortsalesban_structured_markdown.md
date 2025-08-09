Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

cShortSalesBan
==========

Returns a list of short sales bans for counterparties

**POST api/cShortSalesBan**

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
    [
        1,            // Counterparty id
        "BTC",        // Asset name
        1,            // banned by me
    ],
    [
        1,            // Counterparty id
        "USD",        // Asset name
        2,            // banned by the CP
    ],
    [
        2,            // Counterparty id
        "BTC",        // Asset name
        3,            // banned both by me and the CP
    ]
]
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

Efx::ClientId

*Optional*. Returns a list of short sales bans for specified counterparty.
Returns a list of short sales bans for all counterparties otherwise.

filter

string

*Optional* *field* for master accounts only (FM Liquidity Match).
- absent or "all": returns full deals history
- "subaccounts": returns deals history with subaccounts
- "external": returns deals history with external counterparties

**Response description**

Field name

Type

Description

Array of shortSalesBan

Array of counterparties and assets for which short sales ban is set

**shortSalesBan**

Array[3]

0

Efx::ClientId

Counterparty Id

1

string

Asset name

2

int32

Short sales ban flags:

flag & 1 = banned by client

flag & 2 = banned by counterparty

[PreviousdelCAssetLimit](/api-reference/rest-api/risk-management/delcassetlimit)[NextsetShortSalesBan](/api-reference/rest-api/risk-management/setshortsalesban)

Last updated 1 year ago