Copy           API Reference      Websocket API     Feed 'L' - Counterparty limits  Counterparty limits feed    *+*]:mt-5 whitespace-pre-wrap">  Requests      Subscribe          Unsubscribe               Copy                    Copy                 Feed handling      Definitions          Possible updates          Feed update example               Copy      limit =
"ownLimit"  :      ,
"mutualLimit"  :
['L', 0, 'S', array of limit]
// limit added
['L', 0, '+', limit]
// limit modified
['L', 0, 'M', limit]
// limit removed
['L', 0, '-', limit]
// failed to subscribe
['L', 0, 'Z', 2]
// unsubscribed
['L', 0, 'U', 0]             Copy     applyToSnapshot(prevSnapshot, feed, action, data)
case '+':
case 'M':
break
case '-':