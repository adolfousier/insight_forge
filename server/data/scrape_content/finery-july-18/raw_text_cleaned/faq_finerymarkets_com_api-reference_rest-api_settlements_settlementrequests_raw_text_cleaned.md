Copy           API Reference      REST API      Settlements     settlementRequests  Returns requests for incoming and outgoing settlement    *+*]:mt-5 whitespace-pre-wrap">  POST api/settlementRequests      Payload          200 OK          400 Bad request               Copy                    Copy      [
[                          // Incoming requests array
4  ,                   // Counterparty id
"BTC"  ,               // Currency name
0  ,                   // Flags
6700000000  ,          // Requested amount
"your comment"  ,      // Comment
1634406457410  ,       // Expiration time
"BTC"  ,               // Transaction network
123456  ,              // Request id
1634405457410        // Creation time
[                          // Outgoing requests array
"USD"  ,
""  ,
0  ,                    // Request won't be cancelled
""                    // Network is not specified
123456  ,               // Request id
1634405457410         // Creation time
]              Copy               Request parameters       Field name  Type  Description    *+*]:border-t" role="rowgroup">    filter      string       Optional   field  for master accounts only (FM Liquidity Match).
- absent or "all": returns settlement requests for all counterparties
- "subaccounts": returns  settlement requests for sub-accounts
- "external": returns settlement requests for external counterparties         Response description       Field name  Type  Description    *+*]:border-t" role="rowgroup">          Array[2]      Settlement requests        0      Array of SettlementRequests      Incoming settlement requests        1      Array of SettlementRequests      Outgoing settlement requests         SettlementRequest                           Array[7]              0      Efx::ClientId      Counterparty id        1      string      Currency name        2      Efx::Flags      0 - No flags  1 - Fee paid by recipient        3      Efx::Size      Requested amount. If zero, the full outstanding position is supposed to be settled        4      string      Comment        5      Efx::Timestamp      Request expiration time in milliseconds. If 0, request won't be expired.        6      string      Network or empty.        7      unsigned int64      Request id        8      Efx::Timestamp      Unix timestamp with milliseconds 