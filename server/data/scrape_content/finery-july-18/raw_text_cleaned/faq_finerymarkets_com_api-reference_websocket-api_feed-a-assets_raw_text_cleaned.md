Copy           API Reference      Websocket API     Feed 'A' - Assets  Asset prices feed    *+*]:mt-5 whitespace-pre-wrap">  Requests      Subscribe          Unsubscribe               Copy                    Copy                 Feed handling      Definitions          Possible updates          Feed update example               Copy      asset =                Copy      // snapshot
['A'  ,     0  ,   'S'  ,   [array of assets]]
// assets added
['A'  ,     0  ,   '+'  ,   [array of assets]]
// asset price modified
['A'  ,     0  ,   'M'  ,   [array of assets]]
// assets removed
['A'  ,     0  ,   '-'  ,   [array of assets]]
// failed to subscribe
['A'  ,     0  ,   'Z'  ,     2  ]
// unsubscribed
['A'  ,     0  ,   'U'  ,     0  ]              Copy     applyToSnapshot(prevSnapshot, feed, action, data)
case '+' :
break
case 'M' :
case '-' :