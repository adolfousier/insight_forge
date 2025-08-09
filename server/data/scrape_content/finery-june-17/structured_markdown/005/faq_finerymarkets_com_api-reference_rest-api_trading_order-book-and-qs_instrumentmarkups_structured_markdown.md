1. [API Reference](/api-reference)
3. [REST API](/api-reference/rest-api)
5. [Trading](/api-reference/rest-api/trading)
7. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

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
        2000        // Ask markup
    ],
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

Array[4]

0

Efx::ClientID

Counterparty id

1

string

Instrument name

2

int

Bid markup value

3

int

Ask markup value

[Previouspositions](/api-reference/rest-api/trading/order-book-and-qs/positions)[NextaddInstrumentMarkups](/api-reference/rest-api/trading/order-book-and-qs/addinstrumentmarkups)

Last updated 9 months ago