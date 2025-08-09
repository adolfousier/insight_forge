API Reference      Troubleshooting Errors     Error 14  Invalid signature   *+*]:mt-5 whitespace-pre-wrap"> Error 14 Invalid signature may occur when sending a REST request or connecting a WebSocket.           div]:mt-0 [&:is(h3)>div]:mt-0 [&:is(h4)>div]:mt-0 mx-0">Check that you send a payload as a string.          div]:mt-0 [&:is(h3)>div]:mt-0 [&:is(h4)>div]:mt-0 mx-0">Check the signature is correct.     Use the following tests to check the correctness of your signature:   REST Signature test      Copy     // Generate your key and secret
key = "your API key"
secret = "your API secret"
method = "add"
content =      String to be signed:    add   The correct signature should be exactly the same:      xvWE5m9bLUOx6TubJsXbnHPfdmYGvlbma2kuRPma0smOq47yRsG4LCak/hozAiQq    Websocket signature test      Copy     key = "RlZ4sKsHSr5zmYKIzbtf772J9y9gx8nekd8COrawI5V"
secret = "cZpZ1vwzOaXuiONfIQVg8h6za97FoHhrwwgoSCNwDAR"
content =      String to be signed:      The correct signature should be exactly the same:   KCn9rlqILiifROYfgpGmRtvgBzSCJa/2KJ31oPKbcyE6D+BaTVfFMXo8kDwQtBC/       Previous  Error 7        Last updated  1 year ago