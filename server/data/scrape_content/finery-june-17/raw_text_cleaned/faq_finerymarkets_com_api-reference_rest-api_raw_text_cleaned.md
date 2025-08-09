API Reference     REST API   *+*]:mt-5 whitespace-pre-wrap"> Use these endpoints to send REST requests      (or      for test environment).  There are general rules for all REST requests:         div]:mt-0 [&:is(h3)>div]:mt-0 [&:is(h4)>div]:mt-0 mx-0">All calls should be signed using key/secret pair          div]:mt-0 [&:is(h3)>div]:mt-0 [&:is(h4)>div]:mt-0 mx-0">All calls are  POST  requests          div]:mt-0 [&:is(h3)>div]:mt-0 [&:is(h4)>div]:mt-0 mx-0">All calls use  application/json  format          div]:mt-0 [&:is(h3)>div]:mt-0 [&:is(h4)>div]:mt-0 mx-0">Additional nonce ( unsigned int64 ) and timestamp ( Efx::Timestamp ) parameters are required          div]:mt-0 [&:is(h3)>div]:mt-0 [&:is(h4)>div]:mt-0 mx-0"> EFX-Key  and  EFX-Sign  HTTP headers are used for authentication     To authenticate a request send additional headers:   EFX-Key : your public key   EFX-Sign : content signature. Concatenate a name of an API method with payload string and sign it with your private key using
let   content   =
let   payload   =     JSON  .stringify  ()
// Put your API keys there
let   key   =     "RlZ4sKsHSr5zmYKIzbtf772J9y9gx8nekd8COrawI5V"
let   secret   =     "cZpZ1vwzOaXuiONfIQVg8h6za97FoHhrwwgoSCNwDAR"
let   signature   =     CryptoJS  .HmacSHA384  (method   +   payload  ,   secret)  .toString  (  CryptoJS  .  enc  .Base64)
const     response     =     axios  (  ,
data  :   payload
default  :