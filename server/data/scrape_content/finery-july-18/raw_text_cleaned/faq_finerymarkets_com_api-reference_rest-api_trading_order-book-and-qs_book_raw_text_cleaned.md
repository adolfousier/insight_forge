Copy           API Reference      REST API      Trading      Order Book & QS     book  Returns a snapshot of the specified order book with max 25 levels on each side    *+*]:mt-5 whitespace-pre-wrap">  POST api/book        Payload          Payload for Masters          200 OK          400 Bad request               Copy                    Copy                    Copy      [
[         // Bids
1100000000000  ,        // Price
11000000              // Size
1099900000000  ,
[         // Asks
1100100000000  ,        // Price
80000000              // Size
1100200000000  ,
]              Copy               Request parameters       Field name  Type  Description    *+*]:border-t" role="rowgroup">    instrument      string      Instrument name        tradable      boolean      Default: false  Whether to  Tradable order book. By default method returns Global order book.        clientId      unsigned int32      Specify the sub-account ID (Only for Master Accounts)         Response description       Filed name  Type  Description    *+*]:border-t" role="rowgroup">          Array[2]      Book        0      Array of Levels      Bid Levels (sorted by descending price)        1      Array of Levels      Ask Levels (sorted by ascending price)         Level       Array[2]              0      Efx::Price      Level price        1      Efx::Size      Level total size             Previous  delAll        Next  voiceTrade        Last updated  5 months ago