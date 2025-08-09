Copy           API Reference      REST API      Risk Management     cShortSalesBan  Returns a list of short sales bans for counterparties    *+*]:mt-5 whitespace-pre-wrap">  POST api/cShortSalesBan      Payload          200 OK          400 Bad request               Copy                  Copy      [
1  ,                // Counterparty id
"BTC"  ,            // Asset name
1  ,                // banned by me
"USD"  ,            // Asset name
2  ,                // banned by the CP
2  ,                // Counterparty id
3  ,                // banned both by me and the CP
]              Copy                 Request parameters       Field name  Type  Description    *+*]:border-t" role="rowgroup">    counterpartyId      Efx::ClientId       Optional . Returns a list of short sales bans for specified counterparty.
Returns a list of short sales bans for all counterparties otherwise.        filter      string       Optional   field  for master accounts only (FM Liquidity Match).
- absent or "all": returns full deals history
- "subaccounts": returns deals history with subaccounts
- "external": returns deals history with external counterparties         Response description       Field name  Type  Description    *+*]:border-t" role="rowgroup">          Array of shortSalesBan      Array of counterparties and assets for which short sales ban is set         shortSalesBan       Array[3]              0      Efx::ClientId      Counterparty Id        1      string      Asset name        2      int32      Short sales ban flags:  flag & 1 = banned by client  flag & 2 = banned by counterparty             Previous  delCAssetLimit        Next  setShortSalesBan        Last updated  1 year ago