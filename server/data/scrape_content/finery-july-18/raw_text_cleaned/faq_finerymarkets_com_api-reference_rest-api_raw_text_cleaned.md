Copy           API Reference     REST API    *+*]:mt-5 whitespace-pre-wrap"> Use these endpoints to send REST requests      (or      for test environment).  There are general rules for all REST requests:         All calls should be signed using key/secret pair          All calls are  POST  requests          All calls use  application/json  format          Additional nonce ( unsigned int64 ) and timestamp ( Efx::Timestamp ) parameters are required           EFX-Key  and  EFX-Sign  HTTP headers are used for authentication     To authenticate a request send additional headers:   EFX-Key : your public key   EFX-Sign : content signature. Concatenate a name of an API method with payload string and sign it with your private key using HMAC SHA384.  In order to protect from attacks, it is required to send a  nonce  and  timestamp . Any new value of nonce must be bigger than the previous one. You may use the same nonce with multiple keys, but make sure its value is constantly increasing.        
let   content   =
let   payload   =     JSON  .stringify  ()
// Put your API keys there
let   key   =     "RlZ4sKsHSr5zmYKIzbtf772J9y9gx8nekd8COrawI5V"
let   secret   =     "cZpZ1vwzOaXuiONfIQVg8h6za97FoHhrwwgoSCNwDAR"
let   signature   =     CryptoJS  .HmacSHA384  (method   +   payload  ,   secret)  .toString  (  CryptoJS  .  enc  .Base64)
const     response     =     axios  (  ,
data  :   payload
default  :