Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [QS Stream Management](/api-reference/rest-api/qs-stream-management)

qs/getStreams
==========

**POST api/qs/getStreams**

Retrieves a list of all created quote streams.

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
}
```

Copy

```
{
}
```

####

[](#request-fields)

Request Fields

 ####

This endpoint does not require any parameters.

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
  "streams": [
    {
      "streamId": <UUID>,
      "instrument": <string>,
      "takers": <array[Efx::ClientId]>
    }
  ]
}
```

Copy

```
{
  "streams": [
    {
      "streamId": "1001c623-c99b-4a06-9577-fd91ae8b600f",
      "instrument": "BTC-EUR",
      "takers": [2]
    }
  ]
}
```

####

[](#response-fields)

Response Fields

 ####

Field

Type

Description

streams

array

List of stream objects

streams[].streamId

UUID

Stream ID, required

streams[].instrument

string

Instrument name

streams[].takers

array[Efx::ClientId]

Takers allowed to receive the stream

streams[].apiKey

string

API key the stream is attached to, optional

[Previousqs/removeStream](/api-reference/rest-api/qs-stream-management/qs-removestream)[Nextqs/addTakerToStream](/api-reference/rest-api/qs-stream-management/qs-addtakertostream)

Last updated 1 month ago