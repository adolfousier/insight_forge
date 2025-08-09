Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [QS Stream Management](/api-reference/rest-api/qs-stream-management)

qs/addTakerToStream
==========

**POST api/qs/addTakerToStream**

Sent by a LP to FM to add a taker to a stream’s consumer list. Adding takers to streams that are available to all takers is not allowed.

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
  "streamId": <string>,
  "takerId": <Efx::ClientId>
}
```

Copy

```
{
  "streamId": "1001c623-c99b-4a06-9577-fd91ae8b600f",
  "takerId": 2
}
```

####

[](#request-fields)

Request Fields

 ####

Field

Type

Description

streamId

string

ID of a stream to update, required

takerId

ClientID

ID of a taker to add, required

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
  "error": <int>
}
```

Copy

```
{
}
```

####

[](#response-fields)

Response Fields

 ####

Field

Type

Description

error

int

Error code, 0 or not present on success, optional

[Previousqs/getStreams](/api-reference/rest-api/qs-stream-management/qs-getstreams)[Nextqs/delTakerFromStream](/api-reference/rest-api/qs-stream-management/qs-deltakerfromstream)

Last updated 1 month ago