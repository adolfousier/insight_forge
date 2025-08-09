### FAQ's
#### Q1: What is the purpose of the setSubaccountLimit API endpoint?
The setSubaccountLimit API endpoint is used to set or modify a sub-account limit, and it is only accessible to masters.

#### Q2: What is the HTTP method used for the setSubaccountLimit API endpoint?
The setSubaccountLimit API endpoint uses the **POST** HTTP method.

#### Q3: What is the URL for the setSubaccountLimit API endpoint?
The URL for the setSubaccountLimit API endpoint is **api/setSubaccountLimit**.

#### Q4: What are the required parameters for the setSubaccountLimit API endpoint?
The required parameters for the setSubaccountLimit API endpoint are:
* **subaccountId**: The sub-account ID.
* **limits**: An object containing the limit details, including:
	+ **grossLimit**: The gross limit size.
	+ **currency**: The currency name.
	+ **markup**: The markup that is applied to the raw prices (optional).
	+ **margins**: An object containing the margin levels, including:
		- **initialMargin**: The initial margin level (optional).
		- **maintenanceMargin**: The maintenance margin level (optional).
		- **restrictedTrading**: The restricted trading level (optional).

#### Q5: What is the format of the payload for the setSubaccountLimit API endpoint?
The payload for the setSubaccountLimit API endpoint is a JSON object with the following format:
```json
{
  "subaccountId": 0,
  "limits": {
    "grossLimit": 12345,
    "currency": "USD",
    "markup": 123,
    "margins": {
      "initialMargin": 3,
      "maintenanceMargin": 2,
      "restrictedTrading": 1
    }
  }
}
```

#### Q6: What are the possible error responses for the setSubaccountLimit API endpoint?
The possible error responses for the setSubaccountLimit API endpoint include:
* **400 Bad Request**: The request was invalid or cannot be processed.
* **200 OK**: The request was successful.

#### Q7: What is the purpose of the markup parameter in the setSubaccountLimit API endpoint?
The markup parameter is used to set a markup that is applied to the raw prices and widens the spread for a sub-account. The markup is optional and can range from -100000 to 100000, which corresponds to -10% to 10%.

#### Q8: What are the restrictions on the margin levels in the setSubaccountLimit API endpoint?
The margin levels have the following restrictions:
* **initialMargin**: Must be greater than or equal to the restricted trading level.
* **maintenanceMargin**: Must be less than or equal to the initial margin level.
* **restrictedTrading**: Must be greater than or equal to the maintenance margin level.

#### Q9: Why is setting an internal limit essential for trading?
Setting an internal limit is essential for trading, even with external counterparties, as it helps to manage risk and prevent excessive trading.

#### Q10: Where can I find more information about the setSubaccountLimit API endpoint?
More information about the setSubaccountLimit API endpoint can be found in the [API Reference](/api-reference) and [REST API](/api-reference/rest-api) documentation, specifically in the [Risk Management](/api-reference/rest-api/risk-management) section.

### Relevant parts of the content used to generate the FAQs:
The following parts of the content were used to generate the FAQs:
* The introduction to the setSubaccountLimit API endpoint, which explains its purpose and accessibility.
* The payload format and parameters, which describe the required and optional fields.
* The error responses, which list the possible error codes and their meanings.
* The descriptions of the markup and margin levels, which explain their purposes and restrictions.
* The note about the importance of setting an internal limit for trading.
* The links to the API Reference, REST API, and Risk Management documentation.