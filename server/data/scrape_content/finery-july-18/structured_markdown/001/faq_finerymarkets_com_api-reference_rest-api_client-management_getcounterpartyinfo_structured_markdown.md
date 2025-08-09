Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Client management](/api-reference/rest-api/client-management)

getCounterpartyInfo
==========

Returns information about one or all connected and invited counterparties.

**POST /getCounterpartyInfo**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "counterpartyId": 5 // Optional
}
```

Copy

```
[
    {
        "clientId": 5,
        "clientType": "taker",
        "username": "Some User",
        "subaccount": true,
        "status": "connected",
        "disabled": false
    },
    ...
]
```

Copy

```
{
  "error": 0
}
```

**Request parameters**

Field name

Type

Description

counterpartyId

Efx::ClientId

*Optional.* The FM ID of the counterparty whose information is to be fetched. If omitted, all known counterparties are returned.

**Response description**

Field name

Type

Description

clientId

Efx::ClientId

Id of the connected client

clientType

string

Type of the connected client: "maker", "taker" or "master"

username

string

*Optional.* Username of the counterparty. Visible only if the counterparty sent or accepted a connection request.

subaccount

bool

*Optional.* True and present only if the counterparty is a subaccount.

status

string

Connection status:
"connected" - connection request has been accepted.
"invite\_sent" - you have sent an invitation to connect, but it has not been accepted yet.
"invite\_pending" - a counterparty sent you an invitation to connect.

disabled

bool

True if the client is disabled. Trading is not allowed with disabled clients.

[PreviouscancelConnectionInvite](/api-reference/rest-api/client-management/cancelconnectioninvite)[NextgetSubaccounts](/api-reference/rest-api/client-management/getsubaccounts)

Last updated 1 month ago