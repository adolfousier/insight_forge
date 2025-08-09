Copy

1. [API Reference](/api-reference)
2. [Websocket API](/api-reference/websocket-api)
3. [QS for Takers](/api-reference/websocket-api/qs-for-takers)

Market Data
==========

[](#bind-event)

Bind Event

----------

Subscribes to quote streams from Makers for a given instrument. This event doesn't subscribe to firm book updates. Only one subscription per instrument is allowed in a single connection.

Event Schema

[](#tab-event-schema)

Event Example

[](#tab-event-example)

Response - Error

[](#tab-response-error)

Copy

```
{
  "event": "bind",
  "reqId": <string>,
  "instrument": <string>,
  "makers": [<Efx::ClientId>]
}
```

Field

Type

Description

event

string

Event type, required

reqId

string

Subscription request ID, required

instrument

string

Instrument name to subscribe to, required

makers

array[uint32]

List of makers to receive quotes from, optional. Default is all makers

Copy

```
{
  "event": "bind",
  "reqId": "1",
  "instrument": "BTC-USD",
  "makers": [1, 2, 3]
}
```

Copy

```
{
  "event": "bind",
  "reqId": "1",
  "error": 300
}
```

An error event will be sent in case of failure.

[](#unbind-event)

Unbind Event

----------

The Unbind Event is sent by a Taker to unsubscribe from the quote streams.

Event Schema

[](#tab-event-schema-1)

Event Example

[](#tab-event-example-1)

Response - Error

[](#tab-response-error-1)

Copy

```
{
  "event": "unbind",
  "reqId": "<string>"
}
```

Field

Type

Description

event

string

Event type, required

reqId

string

Subscription request ID, required

Copy

```
{
  "event": "unbind",
  "reqId": "1"
}
```

Copy

```
{
  "event": "unbind",
  "reqId": "1",
  "error": 101
}
```

[](#market-data-update-fm-to-taker)

Market Data Update (FM to Taker)

----------

This event is sent by FM to a Taker to provide market data updates as a snapshot of the order book.

Event Schema

[](#tab-event-schema-2)

Event Example

[](#tab-event-example-2)

Copy

```
{
  "event": "marketDataUpdate",
  "reqId": "<string>",
  "instrument": "<string>",
  "makerId": "<ClientID>",
  "levels": {
    "asks": [[<uint64>, <int64>]],
    "bids": [[<uint64>, <int64>]]
  }
}
```

Field

Type

Description

event

string

Event type, required

reqId

string

ID of the corresponding bind event, required

instrument

string

Instrument name, required

makerId

ClientID

ID of the maker providing the quotes, required

levels.asks

array[[uint64, int64]]

Price and size for asks

levels.bids

array[[uint64, int64]]

Price and size for bids

Copy

```
{
  "event": "marketDataUpdate",
  "reqId": "1",
  "makerId": 1,
  "instrument": "BTC-USD",
  "levels": {
    "asks": [],
    "bids": []
  }
}
```

[PreviousQS for Takers](/api-reference/websocket-api/qs-for-takers)[NextFIX API](/api-reference/fix-api)

Last updated 1 month ago