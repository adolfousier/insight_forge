Copy           API Reference      Websocket API     Feed 'P' - Positions  Positions, Orders and Settlement Orders feed    *+*]:mt-5 whitespace-pre-wrap"> Please find the position elements description in the   Positions feed documentation .  The P feed is considered obsolete, and one is highly encouraged to use dedicated (S, K, O) feeds instead.
Requests      Subscribe          Unsubscribe               Copy                    Copy                 Feed handling      Definitions          Possible updates          Feed update example               Copy      position = [
0  : currencyName (string)
1  : value (Efx::Size)
2  : counterpartyId (Efx::ClientId)
3  : maxReachablePosition (Efx::Size)
4  : minReachablePosition (Efx::Size)
order = [
0  : instrumentName (string)
1  : orderType (unsigned int  16  )
2  : orderSide (Efx::Side)
3  : orderCancelReason (Efx::CancelReason)
4  : orderId (Efx::OrderId)
5  : clientOrderId (Efx::ClientOrderId)
6  : orderPrice (Efx::Price)
7  : initialSize (Efx::Size)
8  : sizeLeft (Efx::Size)
9  : createdAt (Efx::Timestamp)
10  : bySizeOrByVolume (unsigned int  16  )
deal = [
8  : sizeOrVolumeLeft (Efx::Size)
10  : dealMoment (Efx::Timestamp)
11  : dealId (Efx::DealId)
12  : dealAggressorSide (Efx::Side)
13  : dealPrice (Efx::Price)
14  : dealSize (Efx::Size)
15  : dealVolume (Efx::Size)
16  : dealDelta (Efx::Size)
17  : counterpartyId (Efx::ClientId)
18  : isOrderByVolume (unsigned int  16  )
19  : takerOrderOwnerId (Efx::ClientId)
20  : linkedTo (Efx::DealId)
21  : dealType (DealType)
22  : makerOrderOwnerId (Efx::ClientId)
23  : liquiditySource (Efx::LiquiditySource)
settlementOrder = [
0  : settlementOrderId (Efx::OrderId)
1  : currency  1   (string)
2  : currency  2   (string)
3  : size  1   (Efx::Size)
4  : size  2   (Efx::Size)
5  : createdAt (Efx::Timestamp)
6  : counterpartyId (Efx::ClientId)
7  : network  1   (string)
8  : network  2   (string)
settlementDeal = [
9  : settlementMoment (Efx::Timestamp)
10  : settlementId (Efx::DealId)
]         For detailed positions description    positions             Copy     // snapshot
['P', 0, 'S', [
nextDealOrSettlementOrTransactionId (Efx::DealId),
array of position,
array of order,
array of settlementOrder
// order added
['O', 0, '+', order]
// order executed
['O', 0, 'D', deal]
// order removed
['O', 0, '-', order]
// settlement order added
['S', 0, '+', settlementOrder]
// settlement order modifed
['S', 0, 'M', settlementOrder]
// settlement order executed
['S', 0, 'D', settlementDeal]
// settlement order removed
['S', 0, '-', settlementOrder]
// failed to subscribe
['P', 0, 'Z', 2]
// unsubscribed
['P', 0, 'U', 0]             Copy     applyToSnapshot(prevSnapshot, feed, action, data)
break
case 'O':
case 'D' : else
0 == prevSnapshot[1][i][1])
assetCurrency = null
balanceCurrency = null
assetCurrency) else
balanceCurrency)
// 3) update or remove item
data[8])
case '-' :
case 'S':
case 'M' :
currency1 = null
let currency2 = data[2]
let size2 = data[4]
currency2 == '')
currency2)
currency2 = null
currency1)
// 3) remove item