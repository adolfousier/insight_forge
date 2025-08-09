* Overview

  * [Welcome to Finery Markets](/)
  * [About Our Products](/overview/about-our-products)

    * [FM Liquidity Match](/overview/about-our-products/fm-liquidity-match)

      * [Master Account](/overview/about-our-products/fm-liquidity-match/master-account)
      * [Sub-Account](/overview/about-our-products/fm-liquidity-match/sub-account)

    * [FM Pulse](/overview/about-our-products/fm-pulse)
    * [White Label solution](/overview/about-our-products/white-label-solution)

* Product Features

  * [Onboarding](/product-features/onboarding)
  * [Risk Management](/product-features/risk-management)
  * [Trading](/product-features/trading)

    * [Aggregated Order Book](/product-features/trading/aggregated-order-book)
    * [Firm Order Book](/product-features/trading/firm-order-book)
    * [Pending Limit Orders (GTC)](/product-features/trading/pending-limit-orders-gtc)
    * [RFQ](/product-features/trading/rfq)
    * [Toxic Flow Protection](/product-features/trading/toxic-flow-protection)
    * [Markups](/product-features/trading/markups)
    * [Authorized trading](/product-features/trading/authorized-trading)
    * [Non-Deliverable Trading](/product-features/trading/non-deliverable-trading)
    * [Voice Trading](/product-features/trading/voice-trading)
    * [Interdealer Trading](/product-features/trading/interdealer-trading)

  * [Position Management](/product-features/position-management)
  * [Settlements](/product-features/settlements)

    * [Automated Settlements](/product-features/settlements/automated-settlements)
    * [Addresses](/product-features/settlements/addresses)

  * [Control Center](/product-features/control-center)

    * [Multi-Roles](/product-features/control-center/multi-roles)
    * [Notifications](/product-features/control-center/notifications)
    * [Reporting](/product-features/control-center/reporting)
    * [Bulk Edit](/product-features/control-center/bulk-edit)

  * [Referral program](/product-features/referral-program)

* API Reference

  * [Quick Start with API](/api-reference/quick-start-with-api)

    * [For Market Makers](/api-reference/quick-start-with-api/for-market-makers)
    * [For Takers](/api-reference/quick-start-with-api/for-takers)

  * [Data Types](/api-reference/data-types)
  * [REST API](/api-reference/rest-api)

    * [Client management](/api-reference/rest-api/client-management)

      * [connectCounterparty](/api-reference/rest-api/client-management/connectcounterparty)
      * [cancelConnectionInvite](/api-reference/rest-api/client-management/cancelconnectioninvite)
      * [getCounterpartyInfo](/api-reference/rest-api/client-management/getcounterpartyinfo)
      * [getSubaccounts](/api-reference/rest-api/client-management/getsubaccounts)

    * [RFQ](/api-reference/rest-api/rfq)

      * [getSettings](/api-reference/rest-api/rfq/getsettings)
      * [getSettings (authorized)](/api-reference/rest-api/rfq/getsettings-authorized)
      * [getUserSettings (authorized)](/api-reference/rest-api/rfq/getusersettings-authorized)
      * [setUserSettings (authorized)](/api-reference/rest-api/rfq/setusersettings-authorized)
      * [getProviders](/api-reference/rest-api/rfq/getproviders)
      * [getSessions](/api-reference/rest-api/rfq/getsessions)

    * [Trading](/api-reference/rest-api/trading)

      * [add](/api-reference/rest-api/trading/add)
      * [add (authorized)](/api-reference/rest-api/trading/add-authorized)
      * [Pending limit orders](/api-reference/rest-api/trading/pending-limit-orders)

        * [add (pending limit order)](/api-reference/rest-api/trading/pending-limit-orders/add-pending-limit-order)
        * [add (pending limit order) (authorized)](/api-reference/rest-api/trading/pending-limit-orders/add-pending-limit-order-authorized)
        * [del](/api-reference/rest-api/trading/pending-limit-orders/del)
        * [del (authorized)](/api-reference/rest-api/trading/pending-limit-orders/del-authorized)
        * [delAll](/api-reference/rest-api/trading/pending-limit-orders/delall)
        * [delAll (authorized)](/api-reference/rest-api/trading/pending-limit-orders/delall-authorized)
        * [orders](/api-reference/rest-api/trading/pending-limit-orders/orders)
        * [orders (authorized)](/api-reference/rest-api/trading/pending-limit-orders/orders-authorized)

      * [mod](/api-reference/rest-api/trading/mod)
      * [del](/api-reference/rest-api/trading/del)
      * [delAll](/api-reference/rest-api/trading/delall)
      * [book](/api-reference/rest-api/trading/book)
      * [voiceTrade](/api-reference/rest-api/trading/voicetrade)
      * [liquidationTrade](/api-reference/rest-api/trading/liquidationtrade)
      * [dealHistory](/api-reference/rest-api/trading/dealhistory)
      * [dealHistory (authorized)](/api-reference/rest-api/trading/dealhistory-authorized)
      * [instruments](/api-reference/rest-api/trading/instruments)
      * [positions](/api-reference/rest-api/trading/positions)
      * [instrumentMarkups](/api-reference/rest-api/trading/instrumentmarkups)
      * [addInstrumentMarkups](/api-reference/rest-api/trading/addinstrumentmarkups)
      * [delInstrumentMarkups](/api-reference/rest-api/trading/delinstrumentmarkups)

    * [Settlements](/api-reference/rest-api/settlements)

      * [settlementRequests](/api-reference/rest-api/settlements/settlementrequests)
      * [settlementOrders](/api-reference/rest-api/settlements/settlementorders)
      * [settlementTransactions](/api-reference/rest-api/settlements/settlementtransactions)
      * [settlementHistory](/api-reference/rest-api/settlements/settlementhistory)
      * [settlementTransactionHistory](/api-reference/rest-api/settlements/settlementtransactionhistory)
      * [addIncomingSettlementRequest](/api-reference/rest-api/settlements/addincomingsettlementrequest)
      * [delIncomingSettlementRequest](/api-reference/rest-api/settlements/delincomingsettlementrequest)
      * [delIncomingSettlementCPRequest](/api-reference/rest-api/settlements/delincomingsettlementcprequest)
      * [addOutgoingSettlementTransaction](/api-reference/rest-api/settlements/addoutgoingsettlementtransaction)
      * [addIncomingSettlementTransaction](/api-reference/rest-api/settlements/addincomingsettlementtransaction)
      * [sendSettlementTransaction](/api-reference/rest-api/settlements/sendsettlementtransaction)
      * [commitIncomingSettlementTransaction](/api-reference/rest-api/settlements/commitincomingsettlementtransaction)
      * [delSettlementTransaction](/api-reference/rest-api/settlements/delsettlementtransaction)

    * [Risk Management](/api-reference/rest-api/risk-management)

      * [climits](/api-reference/rest-api/risk-management/climits)
      * [setCLimit](/api-reference/rest-api/risk-management/setclimit)
      * [delCLimit](/api-reference/rest-api/risk-management/delclimit)
      * [enableTrading](/api-reference/rest-api/risk-management/enabletrading)
      * [disableTrading](/api-reference/rest-api/risk-management/disabletrading)
      * [cAssetLimits](/api-reference/rest-api/risk-management/cassetlimits)
      * [setCAssetLimit](/api-reference/rest-api/risk-management/setcassetlimit)
      * [delCAssetLimit](/api-reference/rest-api/risk-management/delcassetlimit)
      * [cShortSalesBan](/api-reference/rest-api/risk-management/cshortsalesban)
      * [setShortSalesBan](/api-reference/rest-api/risk-management/setshortsalesban)
      * [delShortSalesBan](/api-reference/rest-api/risk-management/delshortsalesban)
      * [enableInstrumentsWhitelist](/api-reference/rest-api/risk-management/enableinstrumentswhitelist)
      * [setInstrumentsWhitelist](/api-reference/rest-api/risk-management/setinstrumentswhitelist)
      * [disableInstrumentsWhitelist](/api-reference/rest-api/risk-management/disableinstrumentswhitelist)
      * [instrumentsWhitelist](/api-reference/rest-api/risk-management/instrumentswhitelist)

    * [Non-deliverable Trading](/api-reference/rest-api/non-deliverable-trading)

      * [settings/getOvernightRates](/api-reference/rest-api/non-deliverable-trading/settings-getovernightrates)
      * [settings/setOvernightRates](/api-reference/rest-api/non-deliverable-trading/settings-setovernightrates)

  * [Websocket API](/api-reference/websocket-api)

    * [Feed 'A' - Assets](/api-reference/websocket-api/feed-a-assets)
    * [Feed 'P' - Positions](/api-reference/websocket-api/feed-p-positions)
    * [Feed 'L' - Counterparty limits](/api-reference/websocket-api/feed-l-counterparty-limits)
    * [Feed 'B' - Global order books](/api-reference/websocket-api/feed-b-global-order-books)
    * [Feed 'F' - Tradable order books](/api-reference/websocket-api/feed-f-tradable-order-books)
    * [Feed 'R' - Settlement requests](/api-reference/websocket-api/feed-r-settlement-requests)
    * [Feed 'N' - Settlement transactions](/api-reference/websocket-api/feed-n-settlement-transactions)
    * [Feed 'K' - Positions](/api-reference/websocket-api/feed-k-positions)
    * [Feed 'O' - Orders](/api-reference/websocket-api/feed-o-orders)
    * [Feed 'S' - Settlement orders](/api-reference/websocket-api/feed-s-settlement-orders)
    * [RFQ](/api-reference/websocket-api/rfq)

  * [FIX API](/api-reference/fix-api)

    * [Admin messages](/api-reference/fix-api/admin-messages)
    * [Market Data](/api-reference/fix-api/market-data)
    * [Trade](/api-reference/fix-api/trade)

      * [Trading for Takers](/api-reference/fix-api/trade/trading-for-takers)
      * [Trading for LPs and Masters](/api-reference/fix-api/trade/trading-for-lps-and-masters)

  * [Troubleshooting Errors](/api-reference/troubleshooting-errors)

    * [List of Error Codes](/api-reference/troubleshooting-errors/list-of-error-codes)
    * [Error 3](/api-reference/troubleshooting-errors/error-3)
    * [Error 6](/api-reference/troubleshooting-errors/error-6)
    * [Error 7](/api-reference/troubleshooting-errors/error-7)
    * [Error 14](/api-reference/troubleshooting-errors/error-14)

[Powered by GitBook](<https://www.gitbook.com/?utm_source=content&utm_medium=trademark&utm_campaign=lhEtVTUclDpcNfjGvCeB)>

Page not found
----------

The page you are looking for doesn't exist.