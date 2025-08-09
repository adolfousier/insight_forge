Copy

1. [API Reference](/api-reference)
2. [Websocket API](/api-reference/websocket-api)
3. [QS for Liquidity Providers](/api-reference/websocket-api/qs-for-liquidity-providers)

Market Data
==========

[](#market-data-update)

Market Data Update

----------

Updates indicative book or quotes.

Event Schema

[](#tab-event-schema)

Event Example

[](#tab-event-example)

Copy

```
{
  "event": "marketDataUpdate", // event type, required
  "reqId": <string>, // id of this update, required
  "instrument": <string>, // name of the instrument, conditionally required
  "streamId": <string>, // id of the quote stream, conditionally required
  "levels": {
    "asks": <array[[uint64,int64]]>, // first element - price, second - size
    "bids": <array[[uint64,int64]]> // first element - price, second - size
  } // book snapshot
}
```

Either `streamId` or `instrument` must be provided. The `instrument` can be used to identify the stream if it is associated with the API key used for the connection.

The maker connection will be closed if the market data (MD) update is invalid.

The price must be greater than 0.

The size must be greater than 0 and rounded to the balance step of the corresponding asset.

Copy

```
{
  "event": "marketDataUpdate",
  "reqId": "5",
  "streamId": "82de13e8-2f7e-4359-962e-19c104cabe54",
  "levels": {
    "asks": [[100000000, 100000000]],
    "bids": [[1000000000, 1000000000]]
  }
}
```

[PreviousQS for Liquidity Providers](/api-reference/websocket-api/qs-for-liquidity-providers)[NextTrading](/api-reference/websocket-api/qs-for-liquidity-providers/trading)

Last updated 1 month ago