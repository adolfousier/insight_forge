Copy           API Reference      REST API      Trading      Order Book & QS     dealHistory (authorized)  Returns deal history on behalf of a client. Only for masters    *+*]:mt-5 whitespace-pre-wrap">  POST api/authorized/dealHistory         Method works similar to the  api/dealHistory  with  clientId  additional field       Payload          200 OK          400 Bad request               Copy                    Copy      [
"BTC-USD"  ,           // Instrument name
0  ,                   // Order type
0  ,                   // Side
0  ,                   // Cancel reason
1234  ,                // Order id
0  ,                   // Client order id
9900000000  ,          // Order price
10000000  ,            // Order initial size or volume
9998000  ,             // Remaining order size or volume
1558051200000  ,       // Order created at
1558052600000  ,       // Deal moment
12  ,                  // Deal id
1  ,                   // Deal aggressor side
9900000000  ,          // Deal price
2000  ,                // Deal size
19800000000000  ,      // Deal volume
100000  ,              // Deal delta
10  ,                  // Taker order owner id
1  ,                   // By size or by volume
0  ,                   // Deal type
15  ,                  // Maker order owner id
0                    // Liquidity source
]              Copy                   Previous  dealHistory        Next  instruments        Last updated  3 months ago