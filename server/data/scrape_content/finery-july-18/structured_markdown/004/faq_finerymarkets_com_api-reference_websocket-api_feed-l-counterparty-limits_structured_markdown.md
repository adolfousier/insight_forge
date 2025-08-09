Copy

1. [API Reference](/api-reference)
2. [Websocket API](/api-reference/websocket-api)

Feed 'L' - Counterparty limits
==========

Counterparty limits feed

**Requests**

Subscribe

[](#tab-subscribe)

Unsubscribe

[](#tab-unsubscribe)

Copy

```
{"event": "bind", "feed": "L"}
```

Copy

```
{"event": "unbind", "feed": "L"}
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
limit =
{
  "counterpartyId": int,
  "tradingPermissions": {
    "ownTradingEnabled": bool,
    "mutualTradingEnabled": bool,
    "ownIncomingFlowEnabled": bool <optional>, // master-master connection only
    "mutualIncomingFlowEnabled": bool <optional>, // master-master connection only
    "ownOutgoingFlowEnabled": bool <optional>, // master-master connection only
    "mutualOutgoingFlowEnabled": bool <optional> // master-master connection only
  },
  "ownLimit": {
    "grossLimit": int,
    "asset": string,
    "limitUtilization": int,
    "equity": int,
    "maintenanceMargin": int <optional>,
    "restrictedTrading": int <optional>,
    "initialMargin": int <optional>
  } <optional>,
  "mutualLimit": {
    "grossLimit": int,
    "asset": string,
    "limitUtilization": int,
    "equity": int,
    "maintenanceMargin": int <optional>,
    "restrictedTrading": int <optional>,
    "initialMargin": int <optional>
  } <optional>
}
```

For the detailed counterparty limit description

[climits](/api-reference/rest-api/risk-management/climits)

Copy

```
// snapshot
['L', 0, 'S', array of limit]

// limit added
['L', 0, '+', limit]

// limit modified
['L', 0, 'M', limit]

// limit removed
['L', 0, '-', limit]

// failed to subscribe
['L', 0, 'Z', 2]

// unsubscribed
['L', 0, 'U', 0]
```

Copy

```
applyToSnapshot(prevSnapshot, feed, action, data) {
    switch (feed) {
        case 'L': {
            switch (action) {
                case 'S': {
                    return [...data]
                }
                case '+': {
                    prevSnapshot.push(data)
                    break
                }
                case 'M': {
                    for (var i in prevSnapshot) {
                        // Update limit for counterparty
                        if (prevSnapshot[i]["counterpartyId"] == data["counterpartyId"]) {
                            prevSnapshot[i] = data
                            break
                        }
                    }
                    break
                }
                case '-': {
                    for (var i in prevSnapshot) {
                        // Delete limit for counterparty
                        if (prevSnapshot[i]["counterpartyId"] == data["counterpartyId"]) {
                            prevSnapshot.splice(i, 1)
                            break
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

[PreviousFeed 'P' - Positions](/api-reference/websocket-api/feed-p-positions)[NextFeed 'B' - Global order books](/api-reference/websocket-api/feed-b-global-order-books)

Last updated 23 days ago