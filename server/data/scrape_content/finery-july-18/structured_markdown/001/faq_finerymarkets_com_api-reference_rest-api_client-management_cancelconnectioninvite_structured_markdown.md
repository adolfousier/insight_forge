Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Client management](/api-reference/rest-api/client-management)

cancelConnectionInvite
==========

Cancel or reject an invitation to connect.

**POST /cancelConnectionInvite**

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

Id of counterparty to cancel or reject an invitation to connect.

[PreviousconnectCounterparty](/api-reference/rest-api/client-management/connectcounterparty)[NextgetCounterpartyInfo](/api-reference/rest-api/client-management/getcounterpartyinfo)

Last updated 2 months ago