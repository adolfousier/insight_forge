Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [QS Stream Management](/api-reference/rest-api/qs-stream-management)

qs/removeStream
==========

**POST api/qs/removeStream**

Deletes an existing quote stream.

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
  "streamId": <UUID>
}
```

Copy

```
{
  "streamId": "49e6ded7-a402-4169-b766-05fd430601cf"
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

UUID

ID of a stream to delete, required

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

Error code, required if the request failed

[Previousqs/addStream](/api-reference/rest-api/qs-stream-management/qs-addstream)[Nextqs/getStreams](/api-reference/rest-api/qs-stream-management/qs-getstreams)

Last updated 1 month ago