API Reference      REST API      Risk Management     setCLimit  Sets or modifies a counterparty limit   *+*]:mt-5 whitespace-pre-wrap">  POST api/setCLimit      Payload          200 OK          400 Bad request               Copy                    Copy                  Copy               Request parameters       Field name  Type  Description    *+*]:border-t" role="rowgroup">    counterpartyId      Efx::ClientId      Counterparty Id        currency      string      Currency name        grossLimit      Efx::Size      Gross limit size        maintenaceMargin      unsigned int32       Optional. For makers and masters only!
Maintenance margin level.
In % multiplied by 1e4.
From 0 to 1000000, that is 0% to 100% of gross limit.        restrictedTrading      unsigned int32       Optional. For makers and masters only!
Restricted trading level.
Should be greater or equal to the maintenance margin.        initialMargin      unsigned int32       Optional. For makers and masters only!
Initial margin level.
Should be greater or equal to the restricted trading level.        takerMarkup      int32       Optional. For makers and masters only!
Set markup that is applied to your raw prices and, eventually, widens spread for the taker. In % multiplied by 1e4.
From -100000 to 100000, that is from 10% to -10%              Only one limit could be set against the counterparty.  Setting the new limit will modify the existing one.        Previous  climits        Next  delCLimit        Last updated  1 year ago