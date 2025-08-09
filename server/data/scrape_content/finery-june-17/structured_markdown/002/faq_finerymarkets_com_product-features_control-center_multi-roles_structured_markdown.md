1. [Product Features](/product-features)
3. [Control Center](/product-features/control-center)

Multi-Roles
==========

Assign roles to your employees and control access to parts of the system

###

[](#do-you-offer-multi-roles-for-my-account)

Do you offer multi-roles for my account?

 ###

Yes, we do. It is available by clicking on your name in the top right corner and following up with users and roles.

###

[](#how-to-add-a-new-new-user-to-my-accont)

How to add a new new user to my accont?

 ###

1. Click on your account name (top right-hand corner)

2. Click on "Users and Roles"

3. Click “Add new user”

4. Specify the user name and the email. Proceed by clicking on "Select permissions"

5. Select the permissions for the user

6. Click on "Create new user"

###

[](#which-roles-may-i-choose-for-the-account)

Which roles may I choose for the account?

 ###

You have the option to select roles available to your employee from the list. Keep in mind that you may select multiple roles and have the right to change them on demand.

**View-mode** - the user will be able to view all the tabs on the platform. However, will be unable to perform any actions. This a default option

**Trading** - the user will be able to execute trades

**Trading limits** - the user will be able to adjust and change trading limits

**Settlement operations** - the user will be able to view open positions and control the settlement process, including committing to transactions, creating them, and making requests for settlement

**API Keys** - provides the rights to issue new API keys for the account and delete current ones.

**User management** - will provide rights to add and delete users, and control existing ones, excluding your master account

###

[](#is-view-mode-the-default-option)

Is View Mode the default option?

 ###

Yes, it is.

###

[](#title-text)

What API methods each role has access to?

 ###

View Mode (Any user)

[](#tab-view-mode-any-user)

API keys

[](#tab-api-keys)

User management

[](#tab-user-management)

Trading

[](#tab-trading)

Settlements

[](#tab-settlements)

Limits

[](#tab-limits)

Sub-accounts

[](#tab-sub-accounts)

Role name in API: **READ\_ONLY**

**Available methods for this role:**

* keys

* getUser

* getUsers

* dealHistory

* settlementHistory

* subaccountsSettlementHistory

* settlementTransactionHistory

* subaccountsSettlementTransactionHistory

* getClientData

* sendTakerInviteLink

* cancelInviteLink

* getInvitesList

* getSignatoryData

* book

* getUsername

* instruments

* climits

* cAssetLimits

* cShortSalesBan

* cSubaccountsShortSalesBan

* instrumentsWhitelist

* instrumentMarkups

* positions

* settlementRequests

* subaccountsSettlementRequests

* settlementTransactions

* subaccountsSettlementTransactions

* getSubaccounts

* subaccountsLimits

* subaccountsDealHistory

* subaccountsAssetLimits

* getClientType

* getCounterpartyInfo

Role name in API: **ALLOW\_API\_KEY\_MANAGEMENT**

**Available methods for this role:** everything in View Mode plus:

* addKey

* delKey

Role name in API: **ALLOW\_USER\_MANAGEMENT**

**Available methods for this role:** everything in View Mode plus:

* addUser

* delUser

* updateUserAccessRights

Role name in API: **ALLOW\_TRADING**

**Available methods for this role:** everything in View Mode plus:

* add

* mod

* del

* delAll

* voiceTrade

* liquidationTrade

Role name in API: **ALLOW\_SETTLEMENTS**

**Available methods for this role:** everything in View Mode plus:

* addIncomingSettlementRequest

* delIncomingSettlementRequest

* delIncomingSettlementCPRequest

* addOutgoingSettlementTransaction

* addIncomingSettlementTransaction

* sendOutgoingSettlementTransaction

* sendSettlementTransaction

* delOutgoingSettlementTransaction

* delSettlementTransaction

* commitIncomingSettlementTransaction

Role name in API: **ALLOW\_LIMITS\_MANAGEMENT**

**Available methods for this role:** everything in View Mode plus:

* setCLimit

* delCLimit

* setCAssetLimit

* delCAssetLimit

* setShortSalesBan

* delShortSalesBan

* enableTrading

* disableTrading

* setInstrumentsWhitelist

* enableInstrumentsWhitelist

* disableInstrumentsWhitelist

* addInstrumentMarkups

* delInstrumentMarkups

* setSubaccountLimit

* delSubaccountLimit

Role name in API: **ALLOW\_SUBACCOUNTS\_MANAGEMENT**

**Available methods for this role:** everything in View Mode plus:

* sendSubaccountInvite

* disableSubaccount

* enableSubaccount

As you can see from the above, all roles also have access to all methods available to the "View Mode" access level.

###

[](#my-employee-needs-to-reset-the-2fa-or-password-what-should-i-do)

My employee needs to reset the 2FA or password, what should I do?

 ###

You would need to delete the user and then add them again.

<img alt="" class="block ZoomImage_zoomImg__teSyL" data-testid="zoom-image" fetchpriority="low" height="2252" loading="lazy" sizes="(max-width: 640px) 400px, 768px" src="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FuDgaLWe9nSo4sl2EEX75%252FScreenshot%25202023-01-24%2520at%25203.48.15%2520PM.png%3Falt%3Dmedia%26token%3D8609e15f-70b8-491f-8785-55739068fc1a&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=47c125aa&amp;sv=2"> srcset="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FuDgaLWe9nSo4sl2EEX75%252FScreenshot%25202023-01-24%2520at%25203.48.15%2520PM.png%3Falt%3Dmedia%26token%3D8609e15f-70b8-491f-8785-55739068fc1a&amp;width=400&amp;dpr=1&amp;quality=100&amp;sign=47c125aa&amp;sv=2> 400w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FuDgaLWe9nSo4sl2EEX75%252FScreenshot%25202023-01-24%2520at%25203.48.15%2520PM.png%3Falt%3Dmedia%26token%3D8609e15f-70b8-491f-8785-55739068fc1a&amp;width=400&amp;dpr=2&amp;quality=100&amp;sign=47c125aa&amp;sv=2> 800w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FuDgaLWe9nSo4sl2EEX75%252FScreenshot%25202023-01-24%2520at%25203.48.15%2520PM.png%3Falt%3Dmedia%26token%3D8609e15f-70b8-491f-8785-55739068fc1a&amp;width=400&amp;dpr=3&amp;quality=100&amp;sign=47c125aa&amp;sv=2> 1200w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FuDgaLWe9nSo4sl2EEX75%252FScreenshot%25202023-01-24%2520at%25203.48.15%2520PM.png%3Falt%3Dmedia%26token%3D8609e15f-70b8-491f-8785-55739068fc1a&amp;width=400&amp;dpr=4&amp;quality=100&amp;sign=47c125aa&amp;sv=2> 1600w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FuDgaLWe9nSo4sl2EEX75%252FScreenshot%25202023-01-24%2520at%25203.48.15%2520PM.png%3Falt%3Dmedia%26token%3D8609e15f-70b8-491f-8785-55739068fc1a&amp;width=768&amp;dpr=1&amp;quality=100&amp;sign=47c125aa&amp;sv=2> 768w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FuDgaLWe9nSo4sl2EEX75%252FScreenshot%25202023-01-24%2520at%25203.48.15%2520PM.png%3Falt%3Dmedia%26token%3D8609e15f-70b8-491f-8785-55739068fc1a&amp;width=768&amp;dpr=2&amp;quality=100&amp;sign=47c125aa&amp;sv=2> 1536w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FuDgaLWe9nSo4sl2EEX75%252FScreenshot%25202023-01-24%2520at%25203.48.15%2520PM.png%3Falt%3Dmedia%26token%3D8609e15f-70b8-491f-8785-55739068fc1a&amp;width=768&amp;dpr=3&amp;quality=100&amp;sign=47c125aa&amp;sv=2> 2304w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FuDgaLWe9nSo4sl2EEX75%252FScreenshot%25202023-01-24%2520at%25203.48.15%2520PM.png%3Falt%3Dmedia%26token%3D8609e15f-70b8-491f-8785-55739068fc1a&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=47c125aa&amp;sv=2> 3072w" style="max-width: 100%; height: auto;" width="3600">

<img alt="" class="block ZoomImage_zoomImg__teSyL" data-testid="zoom-image" fetchpriority="low" height="2252" loading="lazy" sizes="(max-width: 640px) 400px, 768px" src="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FR4d86NswS9jcwNzpyN2y%252FScreenshot%25202023-01-24%2520at%25203.49.19%2520PM.png%3Falt%3Dmedia%26token%3D8238196c-f7ce-4f5e-9adf-0c81e2ff482b&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=5a044457&amp;sv=2"> srcset="<https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FR4d86NswS9jcwNzpyN2y%252FScreenshot%25202023-01-24%2520at%25203.49.19%2520PM.png%3Falt%3Dmedia%26token%3D8238196c-f7ce-4f5e-9adf-0c81e2ff482b&amp;width=400&amp;dpr=1&amp;quality=100&amp;sign=5a044457&amp;sv=2> 400w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FR4d86NswS9jcwNzpyN2y%252FScreenshot%25202023-01-24%2520at%25203.49.19%2520PM.png%3Falt%3Dmedia%26token%3D8238196c-f7ce-4f5e-9adf-0c81e2ff482b&amp;width=400&amp;dpr=2&amp;quality=100&amp;sign=5a044457&amp;sv=2> 800w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FR4d86NswS9jcwNzpyN2y%252FScreenshot%25202023-01-24%2520at%25203.49.19%2520PM.png%3Falt%3Dmedia%26token%3D8238196c-f7ce-4f5e-9adf-0c81e2ff482b&amp;width=400&amp;dpr=3&amp;quality=100&amp;sign=5a044457&amp;sv=2> 1200w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FR4d86NswS9jcwNzpyN2y%252FScreenshot%25202023-01-24%2520at%25203.49.19%2520PM.png%3Falt%3Dmedia%26token%3D8238196c-f7ce-4f5e-9adf-0c81e2ff482b&amp;width=400&amp;dpr=4&amp;quality=100&amp;sign=5a044457&amp;sv=2> 1600w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FR4d86NswS9jcwNzpyN2y%252FScreenshot%25202023-01-24%2520at%25203.49.19%2520PM.png%3Falt%3Dmedia%26token%3D8238196c-f7ce-4f5e-9adf-0c81e2ff482b&amp;width=768&amp;dpr=1&amp;quality=100&amp;sign=5a044457&amp;sv=2> 768w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FR4d86NswS9jcwNzpyN2y%252FScreenshot%25202023-01-24%2520at%25203.49.19%2520PM.png%3Falt%3Dmedia%26token%3D8238196c-f7ce-4f5e-9adf-0c81e2ff482b&amp;width=768&amp;dpr=2&amp;quality=100&amp;sign=5a044457&amp;sv=2> 1536w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FR4d86NswS9jcwNzpyN2y%252FScreenshot%25202023-01-24%2520at%25203.49.19%2520PM.png%3Falt%3Dmedia%26token%3D8238196c-f7ce-4f5e-9adf-0c81e2ff482b&amp;width=768&amp;dpr=3&amp;quality=100&amp;sign=5a044457&amp;sv=2> 2304w, <https://faq.finerymarkets.com/~gitbook/image?url=https%3A%2F%2F1906424770-files.gitbook.io%2F%7E%2Ffiles%2Fv0%2Fb%2Fgitbook-x-prod.appspot.com%2Fo%2Fspaces%252FlhEtVTUclDpcNfjGvCeB%252Fuploads%252FR4d86NswS9jcwNzpyN2y%252FScreenshot%25202023-01-24%2520at%25203.49.19%2520PM.png%3Falt%3Dmedia%26token%3D8238196c-f7ce-4f5e-9adf-0c81e2ff482b&amp;width=768&amp;dpr=4&amp;quality=100&amp;sign=5a044457&amp;sv=2> 3072w" style="max-width: 100%; height: auto;" width="3600">

1. Open Users and Roles

2. Find the employee who needs the reset

3. Click Edit

4. Press on the Bin Icon

5. Confirm the deletion

6. Add new user

[PreviousControl Center](/product-features/control-center)[NextNotifications](/product-features/control-center/notifications)

Last updated 7 months ago