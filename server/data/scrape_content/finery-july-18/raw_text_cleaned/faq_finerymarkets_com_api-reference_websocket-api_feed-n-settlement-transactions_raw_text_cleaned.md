Copy           API Reference      Websocket API     Feed 'N' - Settlement transactions  Settlement transaction feed    *+*]:mt-5 whitespace-pre-wrap">  Requests      Subscribe          Unsubscribe               Copy               For detailed settlement transactions description    settlementTransactions             Copy                 Feed handling      Definitions          Possible updates          Feed update example               Copy      settlementTransaction = [
0  : counterpartyId (Efx::ClientId)
1  : currencyName (string)
2  : amount (Efx::Size)
3  : settlementOrderId (Efx::OrderId)
4  : comment (string)
5  : createdAt (Efx::Timestamp)
6  : txId (string)
7  : sentAt (Efx::Timestamp)
8  : transactionFlags (Efx::Flags)
9  : transactionMoment (Efx::Timestamp)
10  : transaction (Efx::DealId)
11  : networkFee (unsigned int  64  )
12  : network (string)
]         For detailed settlement transaction description    settlementTransactions             Copy      // snapshot
['N'  ,     0  ,   'S'  ,   [
0  ,     // Reserved
[incoming settlementTransactions]  ,
[outgoing settlementTransactions]
// add settlement transactions
['N'  ,     0  ,   '+'  ,   [
[new incoming settlementTransactions]  ,
[new outgoing settlementTransactions]
// modify settlement transactions
['N'  ,     0  ,   'M'  ,   [
[received incoming settlementTransactions]  ,
[received outgoing settlementTransactions]
//committed settlement transactions
['N'  ,     0  ,   'D'  ,   [
[committed incoming settlementTransactions]  ,
[committed outgoing settlementTransactions]
// removed settlement transactions
['N'  ,     0  ,   '-'  ,   [
[removed incoming settlementTransactions]  ,
[removed outgoing settlementTransactions]
// failed to subscribe
['N'  ,     0  ,   'Z'  ,     2  ]
// unsubscribed
['N'  ,     0  ,   'U'  ,     0  ]              Copy     applyToSnapshot(prevSnapshot, feed, action, data)
case '+' :
let outgoing of data[1])
break
case 'M' :
case 'D' :
case '-' :