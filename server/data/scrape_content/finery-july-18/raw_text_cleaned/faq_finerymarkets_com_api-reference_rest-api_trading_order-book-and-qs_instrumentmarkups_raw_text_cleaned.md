Copy           API Reference      REST API      Trading      Order Book & QS     instrumentMarkups  Returns a list of instrument markups.    *+*]:mt-5 whitespace-pre-wrap">  POST api/instrumentMarkups      Payload          200 OK          400 Bad request               Copy                    Copy      [
5  ,              // Counterparty id
"BTC-USD"  ,      // Instrument name
1000  ,           // Bid markup
2000  ,           // Ask markup
"incoming"      // Flow direction
null  ,           // Default markup
"outgoing"      // Flow direction
]              Copy                 Request parameters       Field name  Type  Description    *+*]:border-t" role="rowgroup">         Copy     counterpartyId          Efx::ClientID       Optional   field  shows instrument markups for selected counterparty.               Response description       Fiels name  Type  Description    *+*]:border-t" role="rowgroup">          Array of InstrumentMarkups      Array of instrument markups         InstrumentMarkups       Array[5]              0      Efx::ClientID      Counterparty id        1      optional       Instrument name or  null  for default markup.        2      int      Bid markup value        3      int      Ask markup value        4      string      Liquidity flow direction: "incoming" or "outgoing"             Previous  positions        Next  addInstrumentMarkups        Last updated  23 days ago