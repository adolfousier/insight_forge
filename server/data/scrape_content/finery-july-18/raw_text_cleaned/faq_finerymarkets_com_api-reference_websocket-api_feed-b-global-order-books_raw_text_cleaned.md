Copy           API Reference      Websocket API     Feed 'B' - Global order books  Global book feed, returns only first 25 book levels    *+*]:mt-5 whitespace-pre-wrap">  Requests      Subscribe          Unsubscribe               Copy                   Use instrument name  as  "feedId"  value to subscribe on instrument book           Copy                 Feed handling      Definitions          Possible updates          Feed update example               Copy      bookLevel = [
0  : price (Efx::Price)
1  : size (Efx::Size)
]             Global book feed sends full snapshot updates.    For a detailed book description    book             Copy      // snapshot
['B'  ,   feed_id  ,   'S'  ,   [
array of bid bookLevel  ,
array of ask boolLevel
// failed to subscribe
['B'  ,   feed_id  ,   'Z'  ,     2  ]
// unsubscribed
['B'  ,   feed_id  ,   'U'  ,     0  ]              Copy      applyToSnapshot  (prevSnapshot  ,   feed  ,   action  ,   data)
break