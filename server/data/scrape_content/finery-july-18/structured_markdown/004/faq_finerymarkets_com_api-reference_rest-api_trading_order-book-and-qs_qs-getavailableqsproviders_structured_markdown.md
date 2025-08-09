Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Trading](/api-reference/rest-api/trading)
4. [Order Book & QS](/api-reference/rest-api/trading/order-book-and-qs)

qs/getAvailableQsProviders
==========

Returns the list of available providers to take from

**POST api/qs/getAvailableQsProviders**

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
  "providers": {
    "<instrument_name>": [
      <Efx::ClientId>
    ]
  },
  "providerSupportedOrderTypes": {
    "<Efx::ClientId>": [<string>]
  }
}
```

Copy

```
{
  "providers": {
    "BTC-EUR": [1],
    "BTC-USD": [1]
  },
  "providerSupportedOrderTypes": {
    "1": ["limitFOK", "limitIOC"]
  }
}
```

####

[](#response-fields)

Response Fields

 ####

Field

Type

Description

providers

dict

\<instrument\_name\>

array

List of IDs for available providers for the instrument \<instrument\_name\>

providerSupportedOrderTypes

dict

\<Efx::ClientID\>

array

List of taker order types supported by the provider with the corresponding FM ID.

The array may contain one or more of the following values: "limitFOK", "limitIOC", "marketFOK", "marketIOC"

[PreviousdelInstrumentMarkups](/api-reference/rest-api/trading/order-book-and-qs/delinstrumentmarkups)[NextRFQ](/api-reference/rest-api/trading/rfq)

Last updated 15 days ago