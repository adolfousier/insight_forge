Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

instrumentMarkups
==========

Returns a list of instrument markups.

**POST api/instrumentMarkups**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "counterpartyId": 5
}
```

Copy

```
[
    [
        5,          // Counterparty id
        "BTC-USD",  // Instrument name
        1000,       // Bid markup
        2000,       // Ask markup
        "incoming"  // Flow direction
    ],
    [
        5,          // Counterparty id
        null,       // Default markup
        1000,       // Bid markup
        2000,       // Ask markup
        "outgoing"  // Flow direction
    ],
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

Copy

```
counterpartyId
```

Efx::ClientID

*Optional* *field* shows instrument markups for selected counterparty.

####

[](#response-description)

Response description

 ####

Fiels name

Type

Description

Array of InstrumentMarkups

Array of instrument markups

**InstrumentMarkups**

Array[5]

0

Efx::ClientID

Counterparty id

1

optional\<string\>

Instrument name or *null* for default markup.

2

int

Bid markup value

3

int

Ask markup value

4

string

Liquidity flow direction: "incoming" or "outgoing"

[Previouspositions](/api-reference/rest-api/trading/order-book-and-qs/positions)[NextaddInstrumentMarkups](/api-reference/rest-api/trading/order-book-and-qs/addinstrumentmarkups)

Last updated 23 days ago