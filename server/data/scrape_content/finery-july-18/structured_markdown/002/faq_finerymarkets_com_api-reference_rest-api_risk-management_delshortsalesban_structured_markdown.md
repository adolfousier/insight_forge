Copy

1. [API Reference](/api-reference)
2. [REST API](/api-reference/rest-api)
3. [Risk Management](/api-reference/rest-api/risk-management)

delShortSalesBan
==========

Allows short sales

**POST api/delShortSalesBan**

Payload

[](#tab-payload)

200 OK

[](#tab-id-200-ok)

400 Bad request

[](#tab-id-400-bad-request)

Copy

```
{
 "counterpartyId": 2, // counterpartyId or counterpartyGroup
 "currencyGroup": "fiat", // currencyId or currencyGroup
}
```

Copy

```
{
    "error": 0
}
```

Copy

```
{
    "error": 2
}
```

**Request parameters**

Field name

Type

Description

counterpartyId

Efx::ClientId

*Optional.* Counterparty Id

counterpartyGroup

string

*Optional.* Counterparty group if setting the rate for a group of counterparties. Values: `'all'`, `'externalTakers'`, `'externalMakers'`, `'externals'`, `'subaccountTaker'`, `'subaccountMaker'`, `'subaccounts'`

currency

string

*Optional.* Currecny name

currencyGroup

string

*Optional.* CurrencyGroup if setting the rate for a group of currencies. Values: `'all'`, `'fiat'`, `'crypto'`, `'stablecoin'`

Either '`counterpartyId`' or '`counterpartyGroup`' parameter should be set.
Either '`currency`' or '`currencyGroup`' parameter should be set.

[PrevioussetShortSalesBan](/api-reference/rest-api/risk-management/setshortsalesban)[NextenableInstrumentsWhitelist](/api-reference/rest-api/risk-management/enableinstrumentswhitelist)

Last updated 1 year ago