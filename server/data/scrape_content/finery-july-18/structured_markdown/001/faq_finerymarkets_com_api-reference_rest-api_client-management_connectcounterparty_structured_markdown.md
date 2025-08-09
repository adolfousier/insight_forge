Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Client management](/api-reference/rest-api/client-management)

connectCounterparty
==========

Send or accept counterparty connection request

**POST /connectCounterparty**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
    "counterpartyId": 5
}
```

Copy

```
{}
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

Id of counterparty to invite or accept invite from.

[PreviousClient management](/api-reference/rest-api/client-management)[NextcancelConnectionInvite](/api-reference/rest-api/client-management/cancelconnectioninvite)

Last updated 2 months ago