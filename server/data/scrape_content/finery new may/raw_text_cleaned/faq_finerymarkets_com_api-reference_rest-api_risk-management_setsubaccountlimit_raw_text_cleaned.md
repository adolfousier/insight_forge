API Reference      REST API      Risk Management     setSubaccountLimit  Sets or modifies a sub-account limit. For masters only   *+*]:mt-5 whitespace-pre-wrap">  POST api/setSubaccountLimit      Payload          200 OK          400 Bad request               Copy
From -100000 to 100000, that is from 10% to -10%         margins       object              initialMargin      integer       Optional.
Initial margin level.
In % multiplied by 1e4.
From 0 to 1000000, that is 0% to 100% of gross limit.
Should be greater or equal to the restricted trading level.        maintenanceMargin      integer       Optional.
Maintenance margin level.
From 0 to 1000000, that is 0% to 100% of gross limit.        restrictedTrading      integer       Optional.
Restricted trading level.
Should be greater or equal to the maintenance margin.                Setting internal limit is essential for trading (even with external counterparties).        Previous  delCLimit        Next  delSubaccountLimit        Last updated  5 days ago