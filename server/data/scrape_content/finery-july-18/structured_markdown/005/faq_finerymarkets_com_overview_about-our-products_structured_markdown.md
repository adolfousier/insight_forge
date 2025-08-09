Copy

1. [Overview](/overview)

About Our Products
==========

Multi-dealer marketplace for businesses in crypto.

Trade with no "last look" with our [Firm Order Book](/product-features/trading/firm-order-book)

Add non-firm liquidity using [Quote Streams](/product-features/trading/quote-streams)

Improve the spread and the total cost of execution with our [Aggregated Order Book](/product-features/trading/aggregated-order-book)

Automate your counterparty relationships, and reduce risk, all on one screen with our [Risk-Management ](/product-features/risk-management)

Streamline position management with our [Position Management](/product-features/position-management)

Trade now, settle later with [Non-deliverable tradi](/product-features/trading/non-deliverable-trading)[ng](/product-features/trading/non-deliverable-trading)

Assign roles to your employees and control access to parts of the system with [Multi-Roles](/product-features/control-center/multi-roles)

Stay in touch with your account activity with our [Notification System](/product-features/control-center/notifications)

Personalize the price stream per taker with our [Markups](/product-features/trading/markups)

Automate your post-trade settlements with our [API](/product-features/settlements/automated-settlements)

[One report ](/product-features/control-center/reporting)that will answer all of the bank's and regulator's questions

Defend against [Toxic flow](/product-features/trading/toxic-flow-protection) with our speed bump

Make data-driven decisions about your trading costs and the activity of your customers with [Pulse](/overview/about-our-products/fm-pulse)

[](#trading)

Trading

----------

###

[](#what-do-i-need-to-start-trading)

What do I need to start trading?

 ###

You need to get access to the production environment [trade.finerymarkets.com](<https://trade.finerymarkets.com/)> and have the trading limits set.

###

[](#how-can-i-make-a-trade)

How can I make a trade?

 ###

You can do it either in GUI or via API. In GUI, open Trading tab where you can see a tradable order book, an order input form and last trades. Choose an asset and then specify price for limit orders, size, side and order type. Feel free to use the Client Order Id field if you need it.

###

[](#what-liquidity-do-i-see-in-the-order-books)

What liquidity do I see in the order books?

 ###

Order book displays accessible liquidity that is unique for a particular taker. If a taker does not have sufficient free Global and/or Counterparty limits, a part of the orders placed by liquidity providers is not displayed and is not tradable.

###

[](#what-is-ioc-and-fok)

What order types do we have?

 ###

These are 3 order types. Market order is an order that must be immediately filled at any market price while Limit order is an order that must be immediately filled at the specified limit price or better. Market and Limit orders may be either IOC or FOK. Additionally, Takers and Masters have access to the GTC orders.

* Immediate-or-Cancel (IOC). If it is not completely filled, the remaining amount will be cancelled. Partial fills are allowed.

* Fill-or-Kill (FOK). FOK order is an order that must be immediately filled entirely. Otherwise, it will be totally cancelled. No partial fills are allowed.

* Pending Limit Order allows takers, sub-takers or masters (on behalf of a client) to place orders at a specific price, even if the orders are not immediately executable. This is a Good 'til canceled (GTC) type of an order.

###

[](#who-is-a-maker-and-who-is-a-taker)

Who is a maker and who is a taker?

 ###

Finery Markets has a maker-taker concept. There are two types of users on the Platform: a maker and a taker.

* A market maker provides liquidity by posting orders to the Order Book; it may use "limit" and "postOnly" order types. Self-trades are prohibited.

* A market taker consumes liquidity and may use "marketIOC", "marketFOK", "limitIOC", "limitFOK" and "Pending Limit Order (GTC)" order types.

A maker's order may be matched only to an order of a taker; maker-maker trading is prohibited. Thus, it may lead to a situation when the price of an ask order is lower than the price of a bid order.

###

[](#do-you-charge-any-fees)

Do you charge any fees?

 ###

\- **Tier 3**: 3 bps applied if the turnover is less than $50 mln
- **Tier 2**: 2 bps applied to the turnover is ≥$50 mln and \< $200 mln
- **Tier 1**: 1 bps applied to the turnover is \>$200 mln

[](#post-trade)

Post-Trade

----------

###

[](#what-is-post-trade-settlement)

What is post-trade settlement?

 ###

As a result of trading, the Platform calculates net positions to settle in real-time. Post-trade counterparty settlement is peer-to-peer and may be in the form of a blockchain transaction, bank wire, or alike. The Platform is never a side to any deal and is not involved in the actual settlement. However, the Platform requires information about settled trades in order to apply updated limits to trading. A settlement (see the Settlements tab) is created when a settlement order is executed (i.e., settled). A settlement order is executed when a settlement transaction (see the Transactions tab) is committed (i.e., confirmed) by a receiving trading party.

###

[](#is-there-any-reporting)

Is there any reporting?

 ###

Yes, you will receive a daily statement showing your limits, open positions, trades and settlement.

###

[](#what-is-an-open-position)

What is an open position?

 ###

The sum of deals and settlements (i.e., settled deals) is an open position. For example, if you have bought 1 BTC for 10000 USD, your open positions are +1 BTC and -10000 USD; if then you have settled 0.6 BTC against 6000 USD and sold 0.4 BTC for 4100 USD, your resulting positions are 1-0.6-0.4=0 BTC and -10000+6000+4100=100 USD. You can see your current open positions on the Trades tab.

###

[](#why-do-i-need-trading-limits)

Why do I need trading limits?

 ###

The central part of the concept is counterparty limits (please read [Limits Explained](<https://finerymarkets.com/assets/files/1cc09a_b6c43485b5104c2c8fc59dd0b32b8a79.pdf)).> You can make a trade only if you have trading limits set and your free limits are positive.

* there are Global limits, which apply to the overall activity of a user, and Counterparty limits, which apply to a particular counterparty of a user

* there are also Net limits and Gross limits

* Net Limit Utilization is equal to the current P&L of all open positions

* Gross Limit Utilization is equal to the max of an abs value of all short positions and abs value of all long positions (see examples below)

The values of each limit are defined and set by a user (via API or in GUI: Trade \> Limits). When calculating utilization, the Platform takes into account open orders and unsettled transactions; worst-case scenario approach is applied. Available for trading Net/Gross limit equals Net/Gross limit minus utilization.

###

[](#what-is-a-gross-limit)

What is a Gross Limit?

 ###

The Gross limit is regulating the maximum possible open position a taker or a maker may open (exposure). You can make a trade only if you have trading limits set and your free limits are positive.
You have 2 limits:

Global Gross Limit

Counterparty Gross Limit (Add new)

Both makers and takers should set a global gross limit to start trading. It regulates the maximum possible open position across **all counterparties**

In order to start trading with each other, counterparties should set their counterparty limits against each other. It regulates the maximum possible open position **with** **a particular counterparty**

Both of the limits use the following formula to calculate the gross limit utilization (exposure): Your exposure=MAX( |SUM(Long positions)|, |SUM(Short positions)| ) *Example of positions expressed in gross limit
The Counterparty Gross limit is 800000 USD*

Asset

Value

Comment

BTC

\+10

If 1 BTC equals 20000 USD

USD

\+200000

ETH

\-300

If 1 ETH equals 1200 USD

Calculation = MAX(|+200000+200000|,|−360000|)
Your exposure equals 400000 USD, and your free gross limit is (800000 − 400000) = 400000 USD. This means that you are able to buy or sell additional 20 BTCs (or equivalent quantities of other assets) at this given moment.

###

[](#what-is-an-equity)

What is an Equity?

 ###

Equity represents the result of your trading in the selected currency (i.e. your balance)EQUITY = SUM(Positions)

Asset

Value

Comment

BTC

\+10

If 1 BTC equals 20000 USD

USD

\+200000

ETH

\-300

If 1 ETH equals 1200 USD

Calculation = (+200000 USD +200000 USD - 360000 USD) = 40000 USD

###

[](#can-i-deposit-or-withdraw-funds)

Can I deposit or withdraw funds?

 ###

No, Finery Markets is a non-custodial platform, however, you will need to settle your open position against a market-maker.

###

[](#how-can-i-settle-my-open-positions)

How can I settle my open positions?

 ###

Finery Markets is a peer-to-peer platform with post-trade settlement. This means that trading parties settle open positions directly with each other. In order to facilitate the settlement process, the Platform provides for a protocol that allows:

* Settlement Request, which is sending and receiving general requests for settlement;

* Settlement Transaction, which is sending and receiving information about a particular settlement transaction.

Settlement Request can be sent to any counterparty with a mutual counterparty limit. It specifies only the asset that an initiator wants to receive. Settlement Transaction is designed to send information about an actual blockchain transaction or a bank wire. Thus, it requires not only eligible counterparty but also an asset and its quantity:

* There is a restriction applied to adding a settlement transaction - the initiator must have a negative position in a specified asset against the counterparty, thus, the specified amount of the asset must be positive. The rationale here is that the initiator can add only such a settlement transaction that reduces the open position of a specified asset. Besides, an initiator cannot send more than it owes.

* Once a settlement transaction is added, a respected settlement order is created in the Platform; to send a settlement transaction an initiator must add TxId (it might be a hash of a blockchain transaction or a bank reference); once a settlement transaction is committed by the recipient, a respected settlement order is executed and a settlement deal is created in the Platform.

###

[](#how-can-i-settle-my-open-positions-1)

What is 'Fee Paid by Recipient'?

 ###

**For Takers**If you intend to request a settlement below the threshold of your Liquidity Provider (Market Maker), put the tick in the “Fee paid by me” checkbox. The fee will be deducted from the requested amount, thus the amount you will receive to your wallet or custodian account will be smaller than the one you have requested. The fee amount will be shown in your settlement history.

If you use API for automated settlements, please note that the amount will not be adjusted in the incoming settlement transaction. You will have to deduct the `Network Fee` from the `Amount` on your end. Hence the amount in the transaction will differ from the amount received by your wallet.

**For Makers**

If the Taker sends the Settlement Request with `Efx::Flags 1` - Fee paid by recipient , kindly note that you must specify the network fee when sending the settlement transaction.

For example:

1. The Taker requests 18 000 USDT with Flag 1

2. Send the 18 000 USDT deducting the fee. For instance 17800 USDT sent and 200 USDTs were the network fee.

3. Upon initializing the the settlement transaction input the 18 000 in amount and 200 in Network fee

[](#api-best-practices)

API best practices

----------

You can find the relevant API documentation [here](<https://faq.finerymarkets.com/api-reference/quick-start-with-api).>

Examples for API implementation on [GitLab](<https://gitlab.com/finery-markets/fm-code-samples)>

###

[](#introduction)

**Introduction**

 ###

Finery Markets offers an extensive list of API methods that cover 100% of the platform’s features. To attain bespoke performance the users must comply with the suggested practices listed below

###

[](#fix-protocol-nuances)

**FIX protocol nuances**

 ###

1. If you are using the FIX protocol, please make sure you don’t have two instances of separate connections from one IP. FM core won’t respond back to the one that attempts to connect later, since we consider that there’s an active logon session already.

2. Please mind that the ‘heartbeat’ functionality is not enabled for FIX sessions at the moment. If you wish to check connectivity, please sent a TEST message instead.

###

[](#connecting-to-market-data)

**Connecting to market data**

 ###

1. We urge connecting only to the instruments intended for trading. You may use instruments whitelisting in the GUI to limit the available instruments.

2. X-check that you are not subscribed or requesting methods that are not in use

3. When using FIX, please use 2 separate API keys. The 1st one is for Market Data, and the 2nd one is for trading.

4. FM Market data is updated every 25 ms per instrument by default. We recommend that you test your system with that load in mind or design a throttling logic on your end. Note that market data throttling doesn’t impact order execution.

###

[](#lp-order-submission-for-lps-and-masters-intending-using-lp-functionality)

**LP Order submission (for LPs and Masters intending using LP functionality)**

 ###

1. The golden standard for supplying liquidity:

   * Whenever you need to modify an order, use **/mod** instead of canceling the previous order and submitting a new one

   * Don’t update the order unless you intend to change price/quantity of the order; your current order won’t expire

   * NB: Finery Markets has a speedbump of 100ms for takers to protect you from the toxic flow

2. We offer markups per pair (individually bid & ask) and per client hence we suggest streaming a raw orders to Finery Markets. The markups can be adjusted via API or GUI

3. There’s a rate limit of 2000 RPS per account on FIX API (and it will be extended to WS)

###

[](#api-keys)

**API keys**

 ###

1. In most cases you have more than one API key. Please always make sure you are using the one with appropriate access level: View only | Trading allowed | Settlements allowed, etc (see [Multi-Roles](<https://faq.finerymarkets.com/product-features/control-center/multi-roles)> for the full list). If you are receiving “Error 3: Not authorised” it’s likely that you are using a wrong API key.

2. Make sure your are not using same API key with multiple asynchronous REST clients, as in this case nonce system may malfunction (which is not a bug, but a valid security alert). In this case you should receive “Error 6: Invalid nonce”.

###

[](#timestamp)

**Timestamp**

 ###

**Q:** How to find the last nonce without a key reset?

**A:** We recommend using a timestamp (e.g., 1674504823). This way, you will always understand the logic behind it, and your next timestamp will always be greater than the previous one.

1. Make sure your system clock is synchronized.

2. Make sure your payload contains a `"timestamp"` field.

3. Make sure you use UTC time.

4. Make sure it is in milliseconds.

5. Make sure the are no delays between setting a timestamp and sending a request.

###

[](#non-trading-api-features)

**Non-trading API features**

 ###

FM API supports all features available in UI, including non-trading (risk management, user management, etc)

1. We recommend avoiding excessive requests on non-trading API features, as that may affect the system performance. Non-trading API features often are more resource consuming and are designed to be less latency sensitive from our end.

2. Here are some examples of non-optimal use of the API and clarifications of recommended behavior.

   1. **Don’t** request trade history after every trade, especially without filters narrowing down the response

      1. Instead: Listen to trade execution report over WS / FIX

   2. **Don’t** update risk limits at every tick of market data to adjust to the conversion rate

      1. Instead: Add instrument limits for the respective asset

   3. Make sure you do not send invalid requests.

   4. Make sure you don’t create too many connections and do not reconnect often.

   5. If you need to request same data frequently, check if it is possible to use a data feed instead.

   6. If you wish to monitor a particular order’s execution, **don’t** request the entire history. Instead:

      1. wait for a response to the request, or

      2. use Feed 'O' to subscribe to a particular order

###

[](#order-size-balance-steps-and-rounding)

Order Size, Balance Steps, and Rounding

 ###

Understanding balance steps and rounding is pivotal for a successful integration. If you're receiving an error "83 Invalid order volume, please check that the data type in the order matches the data type in /add", this section will help you resolve it.

####

[](#internal-units-handling)

Internal units handling

 ####

Price and size must be converted to internal units before order submission, and they must adhere to the instrument's balance step.

**Internal unit = 0.00000001 (1e-8)**

The maximum precision is always 8 decimals.

**How balance steps will impact your order:**

Use `POST api/instruments` to get the balance step value for any instrument. This determines the precision for your order size.

**Example: Submitting an order for 4536.15 USDT**

1. Call `POST api/instruments` → USDT balance step = 100

2. USDT order can be placed with the following precision: 0.00000001 × 100 = 0.000001 (6 decimals)

3. Your order of 4536.15 USDT is valid because it is aligned with the 6 decimal precision

4. Convert the value into internal units: 4536.15 ÷ 0.00000001 = 453615000000

**An invalid example: 4536.1500001 USDT**

* This order will be rejected because it exceeds the 6 decimal precision

* You must it round to 4536.15000 USDT to match the balance step

Error "83 Invalid order volume" occurs when your order size doesn't align with the instrument's balance step

**Common balance steps:**

Currency

Decimals

Balance Step

Example

BTC

8

0.00000001

1.23456789 BTC

USDT

6

0.000001

123.456789 USDT

USD

2

0.01

123.45 USD

EUR

2

0.01

123.45 EUR

####

[](#rounding-rules)

Rounding rules

 ####

FM rounds up or down in favor of the market maker to prevent fraudulent behavior (e.g., repeatedly buying tiny amounts that would round to zero with standard rounding). Rounding in the execution report is side-dependent.

Order side (taker)

Rounding rule

Buy

Volume is always rounded down to the nearest balance step

Sell

Volume is always rounded up to the next nearest balance step

**Which balance step to apply?**

The balance step is applied depending on which data type you use. Let's take USDT-EUR as an example

**Using** `**size**`**:**

* You specify the **quote-currency** amount (e.g., 100 USDT)

* You compute the **quote-currency** amount

* Apply the **quote-currency** balance step (0.000001)

**Using** `**volume**`**:**

* You specify the **base-currency** amount (e.g., 100 EUR)

* You compute the **base-currency** amount

* Apply the **base-currency** balance step (0.01)

* Restrictions: Takers only, Firm Book only

 You cannot use both `size` and `volume` in the same order

**Example of a USDT–EUR**

The order book data is delivered in internal units. Firstly, convert the units:

* Raw data: [86321460, 2794309705200]

* Price: 86321460 / 1e8 = 0.8632146

* Size: 2794309705200 / 1e8 = 27,943.097052 USDT

**Example: Order by** `**size**`

If you are buying as a Taker

Copy

```
Step 0: Buy 27,943.097052 USDT
Step 1: 0.8632146 × 27,943.097052 = 24,120.8893445034 EUR
Step 2: Result (Volume): 24,120.88 EUR (Rounded down to the balance step of EUR (0.01))
```

If you are selling as a Taker

Copy

```
Step 0: Sell 27,943.097052 USDT
Step 1: 0.8632146 × 27,943.097052 = 24,120.8893445034 EUR
Step 2: Result (Volume): 24,120.89 EUR (Rounded up to the balance step of EUR (0.01))
```

###

[](#limit-orders-for-takers)

**Limit orders for takers**

 ###

FM operates under a taker-maker model; takers only consume liquidity. Due to that, **taker accounts cannot create resting limit orders** - orders that are placed in the order book but are not immediately executable because the specified limit price has not yet been reached.

The limit orders available to the taker accounts are:

* LimitIOC - an aggressive (liquidity consuming) order that attempts to execute at the specified price and is canceled immediately after the attempt, regardless whether it has been filled, partially filled or not filled at all. ‘IOC’ stands for ‘immediate or cancel’

* LimitFOK - an aggressive (liquidity consuming) order that attempts to be immediately fully filled at the specified price and is canceled if that’s impossible. ‘FOK’ stands for ‘fill or kill’

Example:

**Size**

**Price**

3

60000

2

58200

4

58100

2

58000

Imagine the table above is our tradable Bitcoin order book. Under such market conditions:

* A limitIOC buy order with size = 3, price = 58100 will get filled with 2 BTC @ 58000 and 1 BTC at 58100

* A limitIOC buy order with size = 3, price = 57000 will be canceled unfilled (because there are no asks at this price at all)

* A limitFOK buy order with size = 3, price = 58500 will get filled with 2 BTC @ 58000 and 1 BTC at 58100

* A limitFOK buy order with size = 3, price = 58000 will get canceled unfilled (because there’s not enough supply of BTC @ 58000 to fill this order completely)

What is the difference from marketIOC and marketFOK then?

These two orders don’t require a specified price. They attempt to execute (under IOC and FOK logic respectively) without price limitations. In our previous example,

* A limitIOC buy order with size = 10, price = 59000 will get filled with 2 BTC @ 58000, 4 BTC at 58100 and 2 BTC at 58200, and stop at that, as it can’t buy above 59000

* A marketIOC buy order with size = 10, however, will get filled with 2 BTC @ 58000, 4 BTC at 58100, 2 BTC at 58200 and 2 BTC at 60000, never stopping until it gets filled completely or reaches the client’s trading limit

* A marketFOK buy order with size = 3 will get filled with 2 BTC @ 58000 and 1 BTC at 58100

###

[](#api-conformance)

API conformance

 ###

Before going live we strongly recommend to:

1. Provide a short integration document so we’re aware of your planned approach to integration and what methods you plan to use

2. Execute following scenarios on Test environment (see below)

3. Ensure prod-like activity over some period of time (e.g. several hours)

####

[](#scenarios-for-test-environment)

Scenarios for Test environment

 ####

**For Takers**

1. Log in using the provided credentials

2. To obtain the Tradable Order Book, either

   1. subscribe to **Feed 'F'** via [Websocket API](<https://faq.finerymarkets.com/api-reference/websocket-api/feed-f-tradable-order-books),> or

   2. request the **POST api/book** via [Rest API](<https://faq.finerymarkets.com/api-reference/rest-api/book)>

      You will receive a snapshot of the specified order book with max 25 levels on each side: price & size.

3. Choose the instrument you are interested in

4. Try and make the first test trade using the **“/add”** command.

   1. "clientOrderId": you can just use a timestamp

   2. "price" & "size" can be taken from the order book you’ve just received

**For Market Makers**

Please refer to [this scenario](<https://faq.finerymarkets.com/api-reference/quick-start-with-api/for-market-makers).>

[](#technical)

Technical

----------

###

[](#do-you-have-a-testing-environment)

Do you have a testing environment?

 ###

Yes, for testing in the demo environment, please, visit [Request Demo page](<https://finerymarkets.com/demo.html)​>

###

[](#do-you-support-api)

Do you support API?

 ###

Yes, the Platform supports [REST](/api-reference/rest-api) and [WebSocket ](/api-reference/websocket-api)APIs for both view-only and trading purposes.

[PreviousWelcome to Finery Markets](/)[NextFM Liquidity Match](/overview/about-our-products/fm-liquidity-match)

Last updated 1 day ago