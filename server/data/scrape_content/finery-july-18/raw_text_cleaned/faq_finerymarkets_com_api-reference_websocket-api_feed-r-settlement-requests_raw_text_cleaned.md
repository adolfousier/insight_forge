Copy           API Reference      Websocket API     Feed 'R' - Settlement requests  Settlement request feed    *+*]:mt-5 whitespace-pre-wrap">  Requests      Subscribe          Unsubscribe               Copy                    Copy                 Feed handling      Definitions          Possible updates          Feed update example               Copy      settlementRequest = [
0  : counterpartyId (Efx::ClientId)
1  : currencyName (string)
2  : flags (unsigned int  16  )
3  : amount (Efx::Size)
4  : comment (string)
5  : expirationTimestamp(Efx::Timestamp)
6  : network (string)
7  : requestId (unsigned int  64  )
8  : creationTimestamp(Efx::Timestamp)
]         For detailed settlement requests description    settlementRequests             Copy      // snapshot
['R'  ,     0  ,   'S'  ,   [
array of incoming settlementRequest  ,
array of outgoing settlementRequest
// add new settlement requests
['R'  ,     0  ,   '+'  ,   [
array of new incoming settlementRequest  ,
array of new outgoing settlementRequest
// remove settlement requests
['R'  ,     0  ,   '-'  ,   [
array of removed incoming settlementRequest  ,
array of removed outgoing settlementRequest
// failed to subscribe
['R'  ,     0  ,   'Z'  ,     2  ]
// unsubscribed
['R'  ,     0  ,   'U'  ,     0  ]              Copy     applyToSnapshot(prevSnapshot, feed, action, data)
case '+' :
let outgoing of data[1])
break
case '-' :