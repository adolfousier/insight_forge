Copy

1. [Product Features](/product-features)
2. [Trading](/product-features/trading)

RFQ
==========

Trade using RFQ with select liquidity providers

[](#what-is-rfq)

What is RFQ?

----------

RFQ stands for Request for Quote. A trader submits an RFQ to the LP or LPs, specifying the asset, quantity, and trade direction. A master may submit RFQs on behalf of a client. The dealer responds with the execution price for the order.

RFQs are typically valid for only a few seconds, with more volatile assets having shorter validity periods.

[](#what-is-the-difference-between-an-rfq-and-an-aggregated-order-book)

What is the difference between an RFQ and an Aggregated Order Book?

----------

In short, the formats complement each other: standardized trades are executed in the Aggregated Order Book, while less liquid pairs or bulk trades are traded in the RFQ format.

Please refer to the table below for a detailed answer

Question

Aggregated Order Book

RFQ

Where is the trade executed?

In the matching engine of Finery Markets

In the matching engine of the liquidity provider

How would the price feed look like?

Firm book mode offers continuous pricing from various liquidity providers via GUI, REST, WS and FIX

RFQ offers on-demand pricing for a particular pair via GUI and WS

Is it a firm liquidity (no last look) ?

Yes

No

Can the trade be split between two or more liquidity providers?

Yes, to attain the best weighted average price of execution

No, you will have to choose the best price

Can I lock the price for a select period of time?

Once you place an order, the trade is executed and cannot be canceled

Yes, you will have 5 seconds to accept the prices offered by the liquidity providers.

[](#do-all-of-the-liquidity-providers-offer-rfq)

Do all of the Liquidity Providers offer RFQ?

----------

Trading using RFQ is available with select liquidity providers.

[](#how-do-i-enable-rfq-trading-in-my-account)

How do I enable RFQ Trading in my account?

----------

Setting up a trading limit on Finery Markets requires guidance from the customer support team. The liquidity provider or providers of choice will setup a separate instance to Finery Markets. This instance will be linked to your Master or Taker account.

Please send an email to help@finerymarkets.com if you wish to trade using RFQ.

[](#where-can-i-find-rfq)

Where can I find RFQ?

----------

The switch is located at the top of the trading screen. If the RFQ was set by customer support team, you will have RFQ available next to the Firm Book section.

<img alt="" class="block ZoomImage_zoomImg__teSyL" data-testid="zoom-image" fetchpriority="low" height="2090" loading="lazy" sizes="(max-width: 640px) 400px, 768px" src="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FOcjxOzOy99GD5CQdxZBo%252FWhere%2520to%2520find%2520RFQ.png%3Falt%3Dmedia%26token%3D5ff161b0-42f6-4c4a-9b25-fa1cae0ba616&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=dc19a00a&amp;sv=2"> srcset="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FOcjxOzOy99GD5CQdxZBo%252FWhere%2520to%2520find%2520RFQ.png%3Falt%3Dmedia%26token%3D5ff161b0-42f6-4c4a-9b25-fa1cae0ba616&amp;width=400&amp;dpr=1&amp;quality=100&amp;sign=dc19a00a&amp;sv=2> 400w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FOcjxOzOy99GD5CQdxZBo%252FWhere%2520to%2520find%2520RFQ.png%3Falt%3Dmedia%26token%3D5ff161b0-42f6-4c4a-9b25-fa1cae0ba616&amp;width=400&amp;dpr=2&amp;quality=100&amp;sign=dc19a00a&amp;sv=2> 800w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FOcjxOzOy99GD5CQdxZBo%252FWhere%2520to%2520find%2520RFQ.png%3Falt%3Dmedia%26token%3D5ff161b0-42f6-4c4a-9b25-fa1cae0ba616&amp;width=400&amp;dpr=3&amp;quality=100&amp;sign=dc19a00a&amp;sv=2> 1200w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FOcjxOzOy99GD5CQdxZBo%252FWhere%2520to%2520find%2520RFQ.png%3Falt%3Dmedia%26token%3D5ff161b0-42f6-4c4a-9b25-fa1cae0ba616&amp;width=400&amp;dpr=4&amp;quality=100&amp;sign=dc19a00a&amp;sv=2> 1600w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FOcjxOzOy99GD5CQdxZBo%252FWhere%2520to%2520find%2520RFQ.png%3Falt%3Dmedia%26token%3D5ff161b0-42f6-4c4a-9b25-fa1cae0ba616&amp;width=768&amp;dpr=1&amp;quality=100&amp;sign=dc19a00a&amp;sv=2> 768w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FOcjxOzOy99GD5CQdxZBo%252FWhere%2520to%2520find%2520RFQ.png%3Falt%3Dmedia%26token%3D5ff161b0-42f6-4c4a-9b25-fa1cae0ba616&amp;width=768&amp;dpr=2&amp;quality=100&amp;sign=dc19a00a&amp;sv=2> 1536w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FOcjxOzOy99GD5CQdxZBo%252FWhere%2520to%2520find%2520RFQ.png%3Falt%3Dmedia%26token%3D5ff161b0-42f6-4c4a-9b25-fa1cae0ba616&amp;width=768&amp;dpr=3&amp;quality=100&amp;sign=dc19a00a&amp;sv=2> 2304w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FOcjxOzOy99GD5CQdxZBo%252FWhere%2520to%2520find%2520RFQ.png%3Falt%3Dmedia%26token%3D5ff161b0-42f6-4c4a-9b25-fa1cae0ba616&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=dc19a00a&amp;sv=2> 3072w" style="max-width: 100%; height: auto;" width="3584">

[](#how-do-limits-work-for-rfq-trading)

How do limits work for RFQ trading?

----------

Risk management in Finery Markets applies to trades executed via RFQ. Internal limit checks are performed before those of the external provider. Quotes for the requested size will be displayed even if the order exceeds the limit.

[](#how-do-i-make-a-trade-using-rfq)

How do I make a trade using RFQ?

----------

Firstly, refer to the RFQ section at the top of the screen. Secondly, add new instruments you wish to trade

<img alt="" class="block ZoomImage_zoomImg__teSyL" data-testid="zoom-image" fetchpriority="low" height="2090" loading="lazy" sizes="(max-width: 640px) 400px, 768px" src="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FO7PoFuBilrnubxEp6iVj%252FAdd%2520new%2520instuments.png%3Falt%3Dmedia%26token%3Df83ce311-410e-469c-93d9-d1ab9c57116b&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=11d42ff5&amp;sv=2"> srcset="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FO7PoFuBilrnubxEp6iVj%252FAdd%2520new%2520instuments.png%3Falt%3Dmedia%26token%3Df83ce311-410e-469c-93d9-d1ab9c57116b&amp;width=400&amp;dpr=1&amp;quality=100&amp;sign=11d42ff5&amp;sv=2> 400w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FO7PoFuBilrnubxEp6iVj%252FAdd%2520new%2520instuments.png%3Falt%3Dmedia%26token%3Df83ce311-410e-469c-93d9-d1ab9c57116b&amp;width=400&amp;dpr=2&amp;quality=100&amp;sign=11d42ff5&amp;sv=2> 800w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FO7PoFuBilrnubxEp6iVj%252FAdd%2520new%2520instuments.png%3Falt%3Dmedia%26token%3Df83ce311-410e-469c-93d9-d1ab9c57116b&amp;width=400&amp;dpr=3&amp;quality=100&amp;sign=11d42ff5&amp;sv=2> 1200w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FO7PoFuBilrnubxEp6iVj%252FAdd%2520new%2520instuments.png%3Falt%3Dmedia%26token%3Df83ce311-410e-469c-93d9-d1ab9c57116b&amp;width=400&amp;dpr=4&amp;quality=100&amp;sign=11d42ff5&amp;sv=2> 1600w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FO7PoFuBilrnubxEp6iVj%252FAdd%2520new%2520instuments.png%3Falt%3Dmedia%26token%3Df83ce311-410e-469c-93d9-d1ab9c57116b&amp;width=768&amp;dpr=1&amp;quality=100&amp;sign=11d42ff5&amp;sv=2> 768w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FO7PoFuBilrnubxEp6iVj%252FAdd%2520new%2520instuments.png%3Falt%3Dmedia%26token%3Df83ce311-410e-469c-93d9-d1ab9c57116b&amp;width=768&amp;dpr=2&amp;quality=100&amp;sign=11d42ff5&amp;sv=2> 1536w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FO7PoFuBilrnubxEp6iVj%252FAdd%2520new%2520instuments.png%3Falt%3Dmedia%26token%3Df83ce311-410e-469c-93d9-d1ab9c57116b&amp;width=768&amp;dpr=3&amp;quality=100&amp;sign=11d42ff5&amp;sv=2> 2304w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FO7PoFuBilrnubxEp6iVj%252FAdd%2520new%2520instuments.png%3Falt%3Dmedia%26token%3Df83ce311-410e-469c-93d9-d1ab9c57116b&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=11d42ff5&amp;sv=2> 3072w" style="max-width: 100%; height: auto;" width="3584">

 Thirdly, specify the amount in the base currency of the instrument and select the side

<img alt="" class="block ZoomImage_zoomImg__teSyL" data-testid="zoom-image" fetchpriority="low" height="2090" loading="lazy" sizes="(max-width: 640px) 400px, 768px" src="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FlP3VpU6mviTcy2vR1qUs%252FSpecify%2520Amount%2520RFQ.png%3Falt%3Dmedia%26token%3De75bbd96-2274-4b4c-915e-271ad8b928af&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=f4fa7c54&amp;sv=2"> srcset="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FlP3VpU6mviTcy2vR1qUs%252FSpecify%2520Amount%2520RFQ.png%3Falt%3Dmedia%26token%3De75bbd96-2274-4b4c-915e-271ad8b928af&amp;width=400&amp;dpr=1&amp;quality=100&amp;sign=f4fa7c54&amp;sv=2> 400w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FlP3VpU6mviTcy2vR1qUs%252FSpecify%2520Amount%2520RFQ.png%3Falt%3Dmedia%26token%3De75bbd96-2274-4b4c-915e-271ad8b928af&amp;width=400&amp;dpr=2&amp;quality=100&amp;sign=f4fa7c54&amp;sv=2> 800w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FlP3VpU6mviTcy2vR1qUs%252FSpecify%2520Amount%2520RFQ.png%3Falt%3Dmedia%26token%3De75bbd96-2274-4b4c-915e-271ad8b928af&amp;width=400&amp;dpr=3&amp;quality=100&amp;sign=f4fa7c54&amp;sv=2> 1200w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FlP3VpU6mviTcy2vR1qUs%252FSpecify%2520Amount%2520RFQ.png%3Falt%3Dmedia%26token%3De75bbd96-2274-4b4c-915e-271ad8b928af&amp;width=400&amp;dpr=4&amp;quality=100&amp;sign=f4fa7c54&amp;sv=2> 1600w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FlP3VpU6mviTcy2vR1qUs%252FSpecify%2520Amount%2520RFQ.png%3Falt%3Dmedia%26token%3De75bbd96-2274-4b4c-915e-271ad8b928af&amp;width=768&amp;dpr=1&amp;quality=100&amp;sign=f4fa7c54&amp;sv=2> 768w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FlP3VpU6mviTcy2vR1qUs%252FSpecify%2520Amount%2520RFQ.png%3Falt%3Dmedia%26token%3De75bbd96-2274-4b4c-915e-271ad8b928af&amp;width=768&amp;dpr=2&amp;quality=100&amp;sign=f4fa7c54&amp;sv=2> 1536w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FlP3VpU6mviTcy2vR1qUs%252FSpecify%2520Amount%2520RFQ.png%3Falt%3Dmedia%26token%3De75bbd96-2274-4b4c-915e-271ad8b928af&amp;width=768&amp;dpr=3&amp;quality=100&amp;sign=f4fa7c54&amp;sv=2> 2304w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FlP3VpU6mviTcy2vR1qUs%252FSpecify%2520Amount%2520RFQ.png%3Falt%3Dmedia%26token%3De75bbd96-2274-4b4c-915e-271ad8b928af&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=f4fa7c54&amp;sv=2> 3072w" style="max-width: 100%; height: auto;" width="3584">

Upon selecting the side by clicking on BUY or SELL, you will be presented with the prices offered by the Liquidity Providers. The best available price will be highlighted

<img alt="" class="block ZoomImage_zoomImg__teSyL" data-testid="zoom-image" fetchpriority="low" height="2090" loading="lazy" sizes="(max-width: 640px) 400px, 768px" src="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252F16IDB0bZKQYYZRYuOPdn%252FPrices%2520RFQ.png%3Falt%3Dmedia%26token%3D3c6aa76d-2cef-47db-8855-e94d4da5239e&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=f6138db3&amp;sv=2"> srcset="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252F16IDB0bZKQYYZRYuOPdn%252FPrices%2520RFQ.png%3Falt%3Dmedia%26token%3D3c6aa76d-2cef-47db-8855-e94d4da5239e&amp;width=400&amp;dpr=1&amp;quality=100&amp;sign=f6138db3&amp;sv=2> 400w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252F16IDB0bZKQYYZRYuOPdn%252FPrices%2520RFQ.png%3Falt%3Dmedia%26token%3D3c6aa76d-2cef-47db-8855-e94d4da5239e&amp;width=400&amp;dpr=2&amp;quality=100&amp;sign=f6138db3&amp;sv=2> 800w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252F16IDB0bZKQYYZRYuOPdn%252FPrices%2520RFQ.png%3Falt%3Dmedia%26token%3D3c6aa76d-2cef-47db-8855-e94d4da5239e&amp;width=400&amp;dpr=3&amp;quality=100&amp;sign=f6138db3&amp;sv=2> 1200w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252F16IDB0bZKQYYZRYuOPdn%252FPrices%2520RFQ.png%3Falt%3Dmedia%26token%3D3c6aa76d-2cef-47db-8855-e94d4da5239e&amp;width=400&amp;dpr=4&amp;quality=100&amp;sign=f6138db3&amp;sv=2> 1600w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252F16IDB0bZKQYYZRYuOPdn%252FPrices%2520RFQ.png%3Falt%3Dmedia%26token%3D3c6aa76d-2cef-47db-8855-e94d4da5239e&amp;width=768&amp;dpr=1&amp;quality=100&amp;sign=f6138db3&amp;sv=2> 768w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252F16IDB0bZKQYYZRYuOPdn%252FPrices%2520RFQ.png%3Falt%3Dmedia%26token%3D3c6aa76d-2cef-47db-8855-e94d4da5239e&amp;width=768&amp;dpr=2&amp;quality=100&amp;sign=f6138db3&amp;sv=2> 1536w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252F16IDB0bZKQYYZRYuOPdn%252FPrices%2520RFQ.png%3Falt%3Dmedia%26token%3D3c6aa76d-2cef-47db-8855-e94d4da5239e&amp;width=768&amp;dpr=3&amp;quality=100&amp;sign=f6138db3&amp;sv=2> 2304w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252F16IDB0bZKQYYZRYuOPdn%252FPrices%2520RFQ.png%3Falt%3Dmedia%26token%3D3c6aa76d-2cef-47db-8855-e94d4da5239e&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=f6138db3&amp;sv=2> 3072w" style="max-width: 100%; height: auto;" width="3584">

You will have 5 seconds to secure the price. After 5 seconds the price will be refreshed automatically. To accept the price, click on one of them once. In case the trade was unsuccessful, you will see an error message at the bottom left corner

[](#do-the-markups-apply-for-the-sub-accounts)

Do the markups apply for the sub-accounts?

----------

Yes, markups will be applied to trades between the Master and its sub-accounts.

[](#which-api-endpoint-should-i-use-to-trade-using-rfq)

Which API endpoint should I use to trade using RFQ?

----------

Trading is available via WS connection, post-trade and pre-trade requests can be established using REST methods.

###

[](#to-retrieve-settings-list-of-available-providers-and-request-trade-history-please-utilize-the-follow)

To retrieve settings, list of available providers, and request trade history please utilize the following methods

 ###

[getSettings](/api-reference/rest-api/trading/rfq/getsettings)[getProviders](/api-reference/rest-api/trading/rfq/getproviders)[getSessions](/api-reference/rest-api/trading/rfq/getsessions)

###

[](#to-trade-please-refer-to-the-methods-below)

To trade, please refer to the methods below

 ###

Getting quotes, sending requests, and commits are available via the Websocket API:

[RFQ](/api-reference/websocket-api/rfq)

[PreviousQuote streams](/product-features/trading/quote-streams)[NextToxic Flow Protection](/product-features/trading/toxic-flow-protection)

Last updated 2 months ago