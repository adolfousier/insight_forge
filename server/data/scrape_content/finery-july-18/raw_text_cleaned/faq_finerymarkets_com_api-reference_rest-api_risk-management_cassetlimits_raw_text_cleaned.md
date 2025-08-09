Copy           API Reference      REST API      Risk Management     cAssetLimits  Returns Counterparty limits by asset snapshot    *+*]:mt-5 whitespace-pre-wrap">  POST api/cAssetLimits      Payload          200 OK          400 Bad request               Copy                  Copy      [
1  ,                // Counterparty id
"BTC"  ,            // Asset name
100000000  ,        // Gross limit
"BTC"  ,            // Limit currency
null  ,             // CP's gross limit
null  ,             // CP's gross limit currency
"USD"  ,            // Asset name
15000000000  ,      // Gross limit
"EUR"  ,            // Limit currency
2  ,                // Counterparty id
15000000000  ,      // CP's gross limit
"USD"  ,            // CP's gross limit currency
]              Copy               Request parameters       Field name  Type  Description    *+*]:border-t" role="rowgroup">    counterpartyId      Efx::ClientId       Optional . Returns limits by asset for specified counterparty.
Returns limits by asset for all counterparties otherwise.        filter      string       Optional   field  for master accounts only (FM Liquidity Match).
- absent or "all": returns all asset limits
- "subaccounts": returns all asset limits with sub-accounts
- "external": returns all asset limits with external counterparties         Response description       Field name  Type  Description    *+*]:border-t" role="rowgroup">          Array of cAssetLimits      Array of counterparty asset limits         cAssetLimit       Array[6]              0      Efx::ClientId      Counterparty Id        1      string      Asset for which the limit is set        2      Efx::Size      Gross limit        3      string      Limit value currency        4      Efx::Size      Counterparty’s gross limit. May be null.        5      string      CP’s limit value currency. May be null.              The gross limit exposure per asset equals to absolute value of the asset position against any given counterparty.         Previous  disableOutgoingLiquidity        Next  setCAssetLimit        Last updated  9 months ago