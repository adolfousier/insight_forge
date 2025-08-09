1. [API Reference](/api-reference)
3. [REST API](/api-reference/rest-api)
5. [Client management](/api-reference/rest-api/client-management)

getSubaccounts
==========

Get sub-account list. For masters only

**POST /getSubaccounts**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{}
```

Copy

```
[
   {
     "info": {
       "clientId": 0,
       "username": "string",
       "email": "string"},
     "status": "active",
     "createdAt": 0,
     "type": "maker"
  }
]
```

Copy

```
{
  "error": 0
}
```

[PreviousgetCounterpartyInfo](/api-reference/rest-api/client-management/getcounterpartyinfo)[NextTrading](/api-reference/rest-api/trading)

Last updated 1 month ago