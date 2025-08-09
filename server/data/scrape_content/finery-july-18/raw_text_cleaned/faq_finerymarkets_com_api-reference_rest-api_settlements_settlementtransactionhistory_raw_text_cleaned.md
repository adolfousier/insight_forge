Copy           API Reference      REST API      Settlements     settlementTransactionHistory  Returns settlement transaction history    *+*]:mt-5 whitespace-pre-wrap">  POST api/settlementTransactionHistory      Payload          200 OK          400 Bad request               Copy                    Copy      [
3  ,                    // Counterparty id
"USD"  ,                // Currency
1000000000  ,           // Amount
1234  ,                 // Settlement order id
"Something"  ,          // Comment
1558050900000  ,        // Created at
"12ehvb324gg"  ,        // Tx UD
1558067800000  ,        // Sent At
0  ,                    // Reserved flags
1558091300000  ,        // Transaction moment
567  ,                  // Transaction id
1000  ,                 // Network fee
"SWIFT"               // Transaction network
]              Copy                     Request parameters       Field name  Type  Description    *+*]:border-t" role="rowgroup">    filter      string       Optional   field  for master accounts only (FM Liquidity Match).
- absent or "all": returns full settlement transactions history
- "subaccounts": returns settlement transactions history with subaccounts
- "external": returns deals settlement transactions with external counterparties        till      Efx::OrderId      If specified only  settlement transactions with lesser ID        from      Efx::Timestamp      If specified only  settlement transactions with equal or greater creation timestamp        to      Efx::Timestamp      If specified only  settlement transactions with lesser creation timestamp        limit      unsigned int16      Default: 250  Maximum number of items to  (capped at 250)               Response description       Filed name  Type  Description    *+*]:border-t" role="rowgroup">          Array of SettlementTransactions      Settlement Transactions         SettlementTransaction       Array[13]              0      Efx::ClientId      Counterparty Id        1      string      Currency        2      Efx::Size      Amount        3      Efx::OrderId      Settlement Order Id        4      string      Comment        5      Efx::Timestamp      Created at        6      string 