Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Settlements](/api-reference/rest-api/settlements)

settlementHistory
==========

Returns settlement history

**POST api/settlementHistory**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "till": 12345,
    "limit": 10,
    "filterTransactions": false,
    "filter": "all"
}
```

Copy

```
[
    [
        1229,          // Settlement order id
        "BTC",         // Currency 1
        "USD",         // Currency 2
        10000000,      // Size 1
        100000000000,  // Size 2
        1558050900000, // Created at
        2,             // Counterparty id
        "Comment",     // Comment
        0,             // Flags
        1558051900000, // Settlement moment
        245,           // Settlement id
        "BTC",         // Network name 1
        "",            // Network name 2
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

till

Efx::DealId

If specified only return settlements with lesser ID

from

Efx::Timestamp

If specified only return settlements with equal or greater creation timestamp

to

Efx::Timestamp

If specified only return settlements with lesser creation timestamp

limit

unsigned int16

Default: `250`

Maximum number of settlements to return (capped at 250)

filterTransactions

bool

*Optional*. False by default. If true, returns settlement orders created without transaction.

filter

string

*Optional* *field* for master accounts only (FM Liquidity Match).
- absent or "all": returns settlements for all counterparties
- "subaccounts": returns settlements for the sub-accounts
- "external": returns settlements for external counterparties

**Response description**

Field name

Type

Description

Array of settlements

**Settlement**

Array[13]

0

Efx::OrderId

Settlement Order Id

1

string

Currency 1

2

string

Currency 2

3

Efx::Size

Size 1

4

Efx::Size

Size 2

5

Efx::Timestamp

Created At

6

Efx::ClientId

Counterparty Id

7

string

Comment

8

unsigned int16

Flags

9

Efx::Timestamp

Settlement Moment

10

Efx::DealId

Settlement Id

11

string

Network name 1 or empty

12

string

Network name 2 or empty

[PrevioussettlementTransactions](/api-reference/rest-api/settlements/settlementtransactions)[NextsettlementTransactionHistory](/api-reference/rest-api/settlements/settlementtransactionhistory)

Last updated 1 year ago