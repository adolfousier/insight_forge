### FAQ's
#### Q1: What is the purpose of the Counterparty limits feed?
The Counterparty limits feed is used to provide updates on counterparty limits, allowing users to subscribe and unsubscribe to receive these updates.

#### Q2: How do I subscribe to the Counterparty limits feed?
To subscribe to the Counterparty limits feed, you can use the following request: 
```
{"event": "bind", "feed": "L"}
```

#### Q3: How do I unsubscribe from the Counterparty limits feed?
To unsubscribe from the Counterparty limits feed, you can use the following request: 
```
{"event": "unbind", "feed": "L"}
```

#### Q4: What is the format of the feed update example?
The feed update example is in the following format:
```
limit =
{
  "counterpartyId": int,
  "ownLimit": {
    "grossLimit": int,
    "asset": string,
    "limitUtilization": int,
    "equity": int,
    "markup": int,
    "tradingDisabled": bool,
    "maintenanceMargin": int <optional>,
    "restrictedTrading": int <optional>,
    "initialMargin": int <optional>
  } <optional>,
  "mutualLimit": {
    "grossLimit": int,
    "asset": string,
    "limitUtilization": int,
    "equity": int,
    "markup": int,
    "tradingDisabled": bool,
    "maintenanceMargin": int <optional>,
    "restrictedTrading": int <optional>,
    "initialMargin": int <optional>
  } <optional>
}
```

#### Q5: Where can I find more information on counterparty limit description?
For more information on counterparty limit description, you can visit [climits](/api-reference/rest-api/risk-management/climits).

#### Q6: What are the possible updates for the Counterparty limits feed?
The possible updates for the Counterparty limits feed are:
* Snapshot: `['L', 0, 'S', array of limit]`
* Limit added: `['L', 0, '+', limit]`
* Limit modified: `['L', 0, 'M', limit]`
* Limit removed: `['L', 0, '-', limit]`
* Failed to subscribe: `['L', 0, 'Z', 2]`
* Unsubscribed: `['L', 0, 'U', 0]`

#### Q7: How do I apply updates to the snapshot?
You can use the `applyToSnapshot` function to apply updates to the snapshot:
```javascript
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

#### Q8: What is the purpose of the `applyToSnapshot` function?
The `applyToSnapshot` function is used to apply updates to the snapshot, allowing you to manage the counterparty limits feed.

#### Q9: Where can I find more information on the Websocket API?
For more information on the Websocket API, you can visit [Websocket API](/api-reference/websocket-api).

#### Q10: Where can I find more information on the API Reference?
For more information on the API Reference, you can visit [API Reference](/api-reference).

### Relevant parts of the content used to generate the response:
* [API Reference](/api-reference)
* [Websocket API](/api-reference/websocket-api)
* Feed 'L' - Counterparty limits
* Subscribe and unsubscribe requests
* Feed update example
* Counterparty limit description
* Possible updates for the Counterparty limits feed
* `applyToSnapshot` function
* [climits](/api-reference/rest-api/risk-management/climits)
* [PreviousFeed 'P' - Positions](/api-reference/websocket-api/feed-p-positions)
* [NextFeed 'B' - Global order books](/api-reference/websocket-api/feed-b-global-order-books)