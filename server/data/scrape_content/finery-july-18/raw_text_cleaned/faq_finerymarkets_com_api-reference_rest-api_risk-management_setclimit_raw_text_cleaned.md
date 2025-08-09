Copy           API Reference      REST API      Risk Management     setCLimit  Sets or modifies a counterparty limit    *+*]:mt-5 whitespace-pre-wrap">  POST api/setCLimit      Payload          200 OK          400 Bad request               Copy                    Copy                    Copy                 Request parameters       Field name  Type  Description    *+*]:border-t" role="rowgroup">    counterpartyId      Efx::ClientId      Counterparty Id        currency      string      Currency name        grossLimit      Efx::Size      Gross limit size        maintenaceMargin      unsigned int32       Optional. For makers and masters only!
Maintenance margin level.
In % multiplied by 1e4.
From 0 to 1000000, that is 0% to 100% of gross limit.        restrictedTrading      unsigned int32       Optional. For makers and masters only!
Restricted trading level.
Should be greater or equal to the maintenance margin.        initialMargin      unsigned int32       Optional. For makers and masters only!
Initial margin level.
Should be greater or equal to the restricted trading level.              Only one limit could be set against the counterparty.  Setting the new limit will modify the existing one.         Previous  climits        Next  delCLimit        Last updated  22 days ago