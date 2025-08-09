Copy

1. [API Reference](/api-reference)
2. [Websocket API](/api-reference/websocket-api)

Feed 'A' - Assets
==========

Asset prices feed

**Requests**

Subscribe

[](#tab-subscribe)

Unsubscribe

[](#tab-unsubscribe)

Copy

```
{"event": "bind", "feed": "A"}
```

Copy

```
{"event": "unbind", "feed": "A"}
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
asset = {
  "name": string,
  "id": unsigned int32,
  "price": Efx::Price // USD price of the asset
}
```

Copy

```
// snapshot
['A', 0, 'S', [array of assets]]

// assets added
['A', 0, '+', [array of assets]]

// asset price modified
['A', 0, 'M', [array of assets]]

// assets removed
['A', 0, '-', [array of assets]]

// failed to subscribe
['A', 0, 'Z', 2]

// unsubscribed
['A', 0, 'U', 0]
```

Copy

```
applyToSnapshot(prevSnapshot, feed, action, data) {
    switch (feed) {
        case 'A': {
            switch (action) {
                case 'S' : {
                    return data
                }
                case '+' : {
                    for (var asset in data) {
                        prevSnapshot[asset[0]] = asset
                    }
                    break
                }
                case 'M' : {
                    for (var asset in data) {
                        prevSnapshot[asset[0]] = asset
                    }
                    break
                }
                case '-' : {
                    for (var asset in data) {
                        prevSnapshot.delete(asset[0])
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

[PreviousWebsocket API](/api-reference/websocket-api)[NextFeed 'P' - Positions](/api-reference/websocket-api/feed-p-positions)

Last updated 1 year ago