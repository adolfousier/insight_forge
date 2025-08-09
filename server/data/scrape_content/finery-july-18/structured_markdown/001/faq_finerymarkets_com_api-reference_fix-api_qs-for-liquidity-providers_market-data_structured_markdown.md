Copy

1. [API Reference](/api-reference)
2. [FIX API](/api-reference/fix-api)
3. [QS for Liquidity Providers](/api-reference/fix-api/qs-for-liquidity-providers)

Market Data
==========

Every price or size values should be represented with FineryMarkets internal corresponding types.

Description of all the types can be found [here](<https://faq.finerymarkets.com/api-reference/data-types).>

[](#market-data-snapshot-full-refresh-less-than-w-greater-than)

**Market Data - Snapshot/Full Refresh\<W\>**

----------

Market Data messages are used to transmit updates related to the instrument. Each message contains data for a single symbol (instrument) only. If an invalid update is received, it is ignored and the connection will be closed.

Tag

Name

Required

Example

Description

55

Symbol

N

BTC-USD

Instrument. Should match the instrument of the stream with ID StreamID\<20000\>

268

NoMDEntries

Y

1

Number of entries following. 0 for empty book.

269

\=\> MDEntryType

Y

0

Must be the first field of the repeating group. Entry type(see below)

270

\=\> MDEntryPx

Y

1

Price, value of type Price

271

\=\> MDEntrySize

Y

1

Size, value of type Size

20000

StreamID

Y

11e61d3e-804c-4b60-bf27-d217f086a1f9

ID of a stream this update relates to

MDEntryType

Description

0

Bid

1

Offer

<details class="mx-auto w-full decoration-primary/6 page-full-width:ml-0 max-w-3xl page-api-block:ml-0 group/expandable bg-tint-base border border-b-0 border-tint-subtle [&]:mt-[0px] [&:first-child]:mt-5 [&:first-child]:rounded-t-lg [:not(&)_+&]:mt-5 [:not(&)_+&]:rounded-t-lg [&:not(:has(+_&))]:mb-5 [&:not(:has(+_&))]:rounded-b-lg [&:not(:has(+_&))]:border-b" id="example-of-the-message"><summary class="cursor-pointer px-4 pr-10 py-4 relative list-none select-none transition-colors text-tint group-hover/expandable:text-tint-strong group-open/expandable:text-tint-strong [&::-webkit-details-marker]:hidden">Example of the message[](#example-of-the-message)</summary>

Copy

```
8=FIX.4.4|9=489|35=W|34=2|49=<api_key>|52=20250526-14:33:53.808|56=FINERYMARKETS|268=10|269=0|270=500000000|271=500000000|269=0|270=400000000|271=400000000|269=0|270=300000000|271=300000000|269=0|270=200000000|271=200000000|269=0|270=100000000|271=100000000|269=1|270=100000000|271=100000000|269=1|270=200000000|271=200000000|269=1|270=300000000|271=300000000|269=1|270=400000000|271=400000000|269=1|270=500000000|271=500000000|20000=f7657b96-4b8c-4054-bc7a-0cb355363655|10=000
```

</details>

[PreviousQS for Liquidity Providers](/api-reference/fix-api/qs-for-liquidity-providers)[NextTrading](/api-reference/fix-api/qs-for-liquidity-providers/trading)

Last updated 1 month ago