Copy           API Reference      Websocket API     Feed 'K' - Positions  Positions Feed    *+*]:mt-5 whitespace-pre-wrap">  Requests      Subscribe          Unsubscribe               Copy                   Use  currency name or  currency id  as  feedId  value to subscribe to positions in particular currency. If  feedId  field is absent, no filter is applied.           Copy                 Feed handling      Definitions          Possible updates               Copy      position = [
0  : currencyName (string)
1  : value (Efx::Size)
2  : counterpartyId (Efx::ClientId)
3  : maxReachablePosition (Efx::Size)
4  : minReachablePosition (Efx::Size)
]              Copy     // snapshot
['K', feed_id, 'S', [position]]
// new position
['K', feed_id, '+', position]
// update position
['K', feed_id, 'M', position]
// del position
['K', feed_id, '-', position]
// failed to subscribe
['K', feed_id, 'Z', 2]
// unsubscribed
['K', feed_id, 'U', 0]             feed_id  is copied from subscription request and 0 if not provided            Previous  Feed 'N' - Settlement transactions        Next  Feed 'O' - Orders        Last updated  3 months ago