Copy           API Reference      REST API      Settlements     settlementHistory  Returns settlement history    *+*]:mt-5 whitespace-pre-wrap">  POST api/settlementHistory      Payload          200 OK          400 Bad request               Copy                    Copy      [
1229  ,              // Settlement order id
"BTC"  ,             // Currency 1
"USD"  ,             // Currency 2
10000000  ,          // Size 1
100000000000  ,      // Size 2
1558050900000  ,     // Created at
2  ,                 // Counterparty id
"Comment"  ,         // Comment
0  ,                 // Flags
1558051900000  ,     // Settlement moment
245  ,               // Settlement id
"BTC"  ,             // Network name 1
""  ,                // Network name 2
]              Copy               Request parameters       Field name  Type  Description    *+*]:border-t" role="rowgroup">    till      Efx::DealId      If specified only  settlements with lesser ID        from      Efx::Timestamp      If specified only  settlements with equal or greater creation timestamp        to      Efx::Timestamp      If specified only  settlements with lesser creation timestamp        limit      unsigned int16      Default:  250   Maximum number of settlements to  (capped at 250)        filterTransactions      bool       Optional . False by default. If true, returns settlement orders created without transaction.        filter      string       Optional   field  for master accounts only (FM Liquidity Match).
- absent or "all": returns settlements for all counterparties
- "subaccounts": returns  settlements for the sub-accounts
- "external": returns settlements for external counterparties         Response description       Field name  Type  Description    *+*]:border-t" role="rowgroup">          Array of settlements               Settlement       Array[13]              0      Efx::OrderId      Settlement Order Id        1      string      Currency 1        2      string      Currency 2        3      Efx::Size      Size 1        4      Efx::Size      Size 2        5      Efx::Timestamp      Created At        6      Efx::ClientId      Counterparty Id        7      string      Comment        8      unsigned int16      Flags        9      Efx::Timestamp      Settlement Moment        10      Efx::DealId      Settlement Id        11      string      Network name 1 or empty        12      string      Network name 2 or empty             Previous  settlementTransactions        Next  settlementTransactionHistory        Last updated  1 year ago