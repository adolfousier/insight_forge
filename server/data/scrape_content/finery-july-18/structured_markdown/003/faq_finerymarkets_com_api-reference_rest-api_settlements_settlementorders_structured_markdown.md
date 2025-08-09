Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Settlements](/api-reference/rest-api/settlements)

settlementOrders
==========

Returns pending settlement orders

**POST api/settlementOrders**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "filter": "all",
    "filterTransactions": true,
    "counterpartyId": 5
}
```

Copy

```
[
  {
    "settlementOrderId": Efx::OrderId,
    "clientId": Efx::ClientId,
    "counterpartyId": Efx::ClientId,
    "createdAt": Efx::Timestamp,
    "comment": string,
    "flags": uint,
    "currency1": string,
    "size1": Efx::Size,
    "network1": string,  // optional
    "currency2": string, // optional
    "size2": Efx::Size,  // optional
    "network2": string   // optional
  },
  ...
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

filter

string

*Optional field* for master accounts only (FM Liquidity Match):

• absent or "all" – returns settlement orders for all counterparties

• "subaccounts" – returns settlement orders for sub-accounts

• "external" – returns settlement orders for external counterparties

filterTransactions

bool

*Optional*. False by default. If set to true, returns settlement orders created without an associated transaction

counterpartyId

Efx::ClientId

*Optional.* Returns settlement orders associated with the specified counterparty

**Response description**

Field name

Type

Description

0

Array

Array of settlement orders

**SettlementOrder**

settlementOrderId

Efx::OrderId

Settlement order id

clientId

Efx::ClientId

Settlement order client id

counterpartyId

Efx::CounterpartyId

Settlement order counterparty id

createdAt

Efx::Timestamp

Created at

comment

string

Comment

flags

unsigned int16

Settlement order flags
1 - controlled by transaction
2 - external
4 - overnights
8 - forced by admin

currency1

string

First currency name

size1

Efx::Size

The first size represents the amount transferred from the client to the counterparty

network1

string

*Optional*. First network name.

currency2

string

*Optional.* Second currency name.

size2

Efx::Size

*Optional*. The second size represents the amount transferred from the counterparty to the client

network2

string

*Optional*. Second network name

[PrevioussettlementRequests](/api-reference/rest-api/settlements/settlementrequests)[NextsettlementTransactions](/api-reference/rest-api/settlements/settlementtransactions)

Last updated 3 months ago