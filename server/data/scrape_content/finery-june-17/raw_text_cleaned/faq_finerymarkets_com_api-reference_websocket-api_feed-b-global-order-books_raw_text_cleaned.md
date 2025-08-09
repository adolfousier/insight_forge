API Reference      Websocket API     Feed 'B' - Global order books  Global book feed, returns only first 25 book levels   *+*]:mt-5 whitespace-pre-wrap">  Requests      Subscribe          Unsubscribe               Copy                   Use instrument name  as  "feedId"  value to subscribe on instrument book           Copy               Feed handling      Definitions          Possible updates          Feed update example               Copy      bookLevel = [
0  : price (Efx::Price)
1  : size (Efx::Size)
bookUpdate = [
0  : action ('+'  ,   'M'  ,   '-' or '~')
1  : price (Efx::Price)
2  : size (Efx::Size)
"+"   action: book level added
"M"   action: book level size modified
"-"   action: book level removed
"~"   action: top of book removed till specified price,
price and size of a new top level are returned
(both zeros if book side became empty)             If you receive the following update [~, 12300000000, 100000000], then you must delete levels from the existing order book starting from the top of the book and ending with the order at a price of 123 and size of 1. Therefore, price 123 and size 1 is the new top of the book.   If you receive the following update [~, 0, 0], the described side of the book is empty.     For detailed book description    book             Copy     // snapshot
['B', feed_id, 'S', [
array of bid bookLevel,
array of ask boolLevel
// book levels modified
['B', feed_id, 'M', [
array of bid bookUpdate,
array of ask bookUpdate,
// book levels added
['B', feed_id, 'M', [[['+', 300000000000, 10000000]], []]]
// book level size modified
['B', feed_id, 'M', [[['M', 300000000000, 10000000]], []]]
// book levels removed
['B', feed_id, 'M', [[['-', 300000000000, 10000000]], []]]
// till specified price, price and size of a new top level are returned
// (both zeros if book side became empty)
['B', feed_id, 'M', [[['~', 300000000000, 10000000]], []]]
// failed to subscribe
['B', feed_id, 'Z', 2]
// unsubscribed
['B', feed_id, 'U', 0]             Copy     applyToSnapshot(prevSnapshot, feed, action, data)
case 'M' :
!found)
break
case 'M':
case '-':
case '~':
data[1].forEach(item =>