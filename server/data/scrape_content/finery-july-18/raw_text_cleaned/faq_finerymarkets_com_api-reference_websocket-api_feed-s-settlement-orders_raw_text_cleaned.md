Copy           API Reference      Websocket API     Feed 'S' - Settlement orders  Settlement Orders Feed    *+*]:mt-5 whitespace-pre-wrap">    Requests      Subscribe          Unsubscribe               Copy                   Use  currency name  or  currency id  as  feedId  value to subscribe to updates with  currency1  or  currency2  equal to particular currency. If  feedId  field is absent, no filter is applied.           Copy                 Feed handling      Definitions          Possible Updates               Copy      settlementOrder =
settlementDeal =              Copy     // snapshot
['S', feed_id, 'S', [array of settlementOrder]]
// settlement order added
['S', feed_id, '+', [array ofsettlementOrder]]
// settlement order modified
['S', feed_id, 'M', [array of settlementOrder]]
// settlement order executed
['S', feed_id, 'D', [array of settlementDeal]]
// settlement order removed
['S', feed_id, '-', [array of settlementOrder]]
// failed to subscribe
['S', feed_id, 'Z', 2]
// unsubscribed
['S', feed_id, 'U', 0]             feed_id  is copied from the subscription request and 0 if not provided.            Previous  Feed 'O' - Orders        Next  RFQ        Last updated  11 months ago