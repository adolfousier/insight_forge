1. [API Reference](/api-reference)
3. [REST API](/api-reference/rest-api)
5. [Trading](/api-reference/rest-api/trading)
7. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

qs/getAvailableQsProviders
==========

**POST api/qs/getAvailableQsProviders**

Sent by a Taker to FM to get available providers per instrument.

###

[](#request)

Request

 ###

Schema

[](#tab-schema)

Example

[](#tab-example)

Copy

```
{
  "instrument": <string>
}
```

Copy

```
{
  "instrument": "BTC-USD"
}
```

####

[](#request-fields)

Request Fields

 ####

Field

Type

Description

instrument

string

Instrument name, optional

###

[](#response)

Response

 ###

Schema

[](#tab-schema-1)

Example

[](#tab-example-1)

Copy

```
{
  "<instrument_name>": [
    <Efx::ClientId>
  ]
}
```

Copy

```
{
  "BTC-EUR": [1],
  "BTC-USD": [1]
}
```

####

[](#response-fields)

Response Fields

 ####

Field

Type

Description

\<instrument\_name\>

array

List of IDs of available providers for instrument \<instrument\_name\>

[PreviousdelInstrumentMarkups](/api-reference/rest-api/trading/order-book-and-qs/delinstrumentmarkups)[NextRFQ](/api-reference/rest-api/trading/rfq)

Last updated 25 days ago