Copy

1. [API Reference](/api-reference)
2. [Websocket API](/api-reference/websocket-api)

Feed 'R' - Settlement requests
==========

Settlement request feed

**Requests**

Subscribe

[](#tab-subscribe)

Unsubscribe

[](#tab-unsubscribe)

Copy

```
{"event": "bind", "feed": "R"}
```

Copy

```
{"event": "unbind", "feed": "R"}
```

**Feed handling**

Definitions

[](#tab-definitions)

Possible updates

[](#tab-possible-updates)

Feed update example

[](#tab-feed-update-example)

Copy

```
settlementRequest = [
  0: counterpartyId (Efx::ClientId)
  1: currencyName (string)
  2: flags (unsigned int16)
  3: amount (Efx::Size)
  4: comment (string)
  5: expirationTimestamp(Efx::Timestamp)
  6: network (string)
  7: requestId (unsigned int64)
  8: creationTimestamp(Efx::Timestamp)
]
```

For detailed settlement requests description

[settlementRequests](/api-reference/rest-api/settlements/settlementrequests)

Copy

```
// snapshot
['R', 0, 'S', [
  array of incoming settlementRequest,
  array of outgoing settlementRequest
]]

// add new settlement requests
['R', 0, '+', [
  array of new incoming settlementRequest,
  array of new outgoing settlementRequest
]]

// remove settlement requests
['R', 0, '-', [
  array of removed incoming settlementRequest,
  array of removed outgoing settlementRequest
]]

// failed to subscribe
['R', 0, 'Z', 2]

// unsubscribed
['R', 0, 'U', 0]
```

Copy

```
applyToSnapshot(prevSnapshot, feed, action, data) {
    switch (feed) {
        case 'R': {
            switch (action) {
                case 'S' : {
                    return [[...data[0]], [...data[1]]]
                }
                case '+' : {
                    for (let incoming of data[0]) {
                        prevSnapshot[0].push(incoming)
                    }
                    for (let outgoing of data[1]) {
                        prevSnapshot[1].push(outgoing)
                    }
                    break
                }
                case '-' : {
                    for (let incoming of data[0]) {
                        for (var i in prevSnapshot[0]) {
                            if (prevSnapshot[0][i][0] == incoming[0] &&
                                prevSnapshot[0][i][1] == incoming[1]) {
                                prevSnapshot[0].splice(i, 1)
                                break
                            }
                        }
                    }
                    for (let outgoing of data[1]) {
                        for (var i in prevSnapshot[1]) {
                            if (prevSnapshot[1][i][0] == outgoing[0] &&
                                prevSnapshot[1][i][1] == outgoing[1]) {
                                prevSnapshot[1].splice(i, 1)
                                break
                            }
                        }
                    }
                    break
                }
            }
            break
        }
    }
    return prevSnapshot
}
```

[PreviousFeed 'F' - Tradable order books](/api-reference/websocket-api/feed-f-tradable-order-books)[NextFeed 'N' - Settlement transactions](/api-reference/websocket-api/feed-n-settlement-transactions)

Last updated 1 year ago