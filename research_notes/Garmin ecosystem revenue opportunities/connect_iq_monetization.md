# Connect IQ Monetization (as of December 2026)

Method note: All findings come from WebSearch result snippets. WebFetch failed with "host not resolvable / outside allowed network domains" errors for developer.garmin.com, the5krunner.com, gadgetsandwearables.com and dev.to. Primary pages (Garmin App Sales, Price Points, Merchant Onboarding) could not be read in full, so exact price-tier tables, the full buyer-country list and the payout threshold are unverified. Most developer sales figures come from forum posts and a few blogs (heavily the5krunner), not Garmin data.

## 1. Connect IQ Store native payments: launch, fees, countries, prices, refunds/trials, payouts

### Takeaway
Garmin launched native paid apps and watch faces on 6 August 2024. Garmin takes 15% of the tax-exclusive price and charges a $100/year merchant fee. Card fees are absorbed by Garmin; digital services tax and FX costs come out of payouts. Merchants must be legal entities in the US, Canada, Australia, Singapore or "most of the EU". I found no source confirming that Norway, an EEA but non-EU country, is eligible for sellers. Typical prices are $1.99–$7.99.

### Cited Findings
- **Launch:** Paid apps and premium watch faces went live in the Connect IQ Store on 6 Aug 2024, bought via Garmin Pay. The first wave was branded content from Disney (Star Wars, Marvel), TaylorMade, Porsche, NASA and GoPro (GoPro Camera Control app). — [Garmin blog (AU)](https://www.garmin.com/en-AU/blog/?p=3061); [the5krunner, Aug 2024](https://the5krunner.com/2024/08/07/garmin-connect-iq-store-allows-paid-for-apps-using-garmin-pay/); [Advnture](https://www.advnture.com/news/garmin-launches-paid-for-apps-watch-faces-disney-marvel)
- **Launch prices:**
  - Premium faces were $4.99 / £4.99 / €5.99.
  - The GoPro app was $5.99 / £5.99 / €6.99.
  - Some Disney items started at $7.99.
  - Garmin's "suggested retail price" for watch faces was reported as $4.99.
  - [Android Central](https://www.androidcentral.com/wearables/garmin-connect-iq-adds-garmin-pay-premium-watch-faces); [Notebookcheck](https://www.notebookcheck.net/Garmin-announces-premium-watch-faces-and-GoPro-Camera-Control-app.871893.0.html)
- **Revenue share:**
  - Garmin receives 15% of the tax-exclusive price point.
  - Garmin pays the credit card fees.
  - Digital service taxes, where they apply, and currency-conversion costs are withheld from payouts.
  - Third-party monetization systems are still allowed.
  - [Garmin Rumors](https://garminrumors.com/monetizing-apps-on-garmins-connect-iq-store/); [Business Standard](https://www.business-standard.com/technology/tech-news/garmin-connect-iq-store-gets-native-payment-support-more-apps-watch-faces-124080700449_1.html); [Garmin forum thread](https://forums.garmin.com/developer/connect-iq/f/discussion/426202/connect-iq-monetization-system-vs-own-payment-system---increase-in-sales/1995338)
- **Merchant fee:** An annual, non-refundable program fee of $100 is paid during merchant onboarding. — [Garmin Merchant Onboarding](https://developer.garmin.com/connect-iq/monetization/merchant-onboarding)
- **Seller eligibility:** Merchants need a legal entity in the US, Canada, Australia, Singapore or "most of the European Union". Both sole proprietors and organizations are recognized. — [Garmin Merchant Onboarding](https://developer.garmin.com/connect-iq/monetization/merchant-onboarding); [search summary of same page](https://forums.garmin.com/developer/connect-iq/f/connect-iq-web-store/428218/questions-about-becoming-a-connect-iq-merchant-as-an-individual-no-registered-business)
- **Gaps in seller coverage (forum reports):**
  - Developers in Colombia, Israel and Japan report being unable to onboard as merchants.
  - A Croatian individual without a registered business could not complete enrollment.
  - A Japan-based developer sells through KiezelPay instead.
  - Italy was reported missing from the checkout country list (bug marked "acknowledged").
  - [Colombia thread](https://forums.garmin.com/developer/connect-iq/f/connect-iq-web-store/443175/monetization-is-there-any-path-for-a-developer-resident-in-colombia-and-is-the-supported-country-list-current); [Israel thread](https://forums.garmin.com/developer/connect-iq/f/connect-iq-web-store/434222/add-israel-to-supported-merchant-countries); [Japan showcase](https://forums.garmin.com/developer/connect-iq/f/showcase/444450/4-apps-built-solo-from-japan-aurum-cairn-cairn-pro-overwatch); [Italy bug](https://forums.garmin.com/developer/connect-iq/i/bug-reports/bug-italy-is-missing-from-the-merchant-checkout-country-list)
- **Buyer countries:**
  - Garmin's App Sales page has a "Supported Locations for Users" list, and says the list is subject to change. The table did not come through in search, and the page could not be fetched.
  - Colombian buyers are reported as supported even though Colombian sellers are not.
  - [Garmin App Sales](https://developer.garmin.com/connect-iq/articles/monetization/App_Sales.html); [Colombia thread](https://forums.garmin.com/developer/connect-iq/f/connect-iq-web-store/443175/monetization-is-there-any-path-for-a-developer-resident-in-colombia-and-is-the-supported-country-list-current)
- **Norway / Nordics:**
  - The Connect IQ Store app is distributed in Norway and Sweden. On Google Play it ranks #32 in Tools in Norway and #60 in Sweden (AppBrain).
  - I found nothing on whether Norwegian sellers or buyers are supported for paid apps.
  - [AppBrain](https://www.appbrain.com/app/connect-iq%E2%84%A2-store/com.garmin.connectiq); [Apple App Store listing](https://apps.apple.com/us/app/connect-iq-store/id1317652970)
- **EU trader verification:** Garmin's forum has a "trader verification" announcement tied to EU Digital Services Act registration. Garmin directs DSA and merchant-onboarding questions to the Connect IQ team by email. — [Garmin forum](https://forums.garmin.com/developer/connect-iq/b/news-announcements/posts/trader-verification)
- **Price tiers:**
  - Garmin uses a fixed set of tax-exclusive price points and adjusts each tier across countries itself.
  - One blog reports a $2–$100 price range.
  - Observed prices include a $1.99 watch face (Goals, #1 in October 2026), a $2.49 data field sold via KiezelPay, and $4.99–$7.99 for the launch partners.
  - [Garmin Price Points](https://developer.garmin.com/connect-iq/monetization/price-points/); [dev.to (via search summary)](https://dev.to/klukyanov/garmin-watch-faces-the-market-the-prices-and-how-developers-actually-earn-1g9c); [the5krunner Oct 2026 chart](https://the5krunner.com/2026/11/02/goals-tops-garmins-watch-face-chart-for-october/)
- **Payouts:**
  - Payouts are reported as monthly with a $10 minimum balance (blog claim, unverified).
  - Purchases in the last five days of a month roll into the following month's payout.
  - The developer agreement defers the schedule and threshold to Garmin's Documentation.
  - Forum complaints include payments two months late, a payout bug where Garmin told the developer to open a new bank account, and Wise SWIFT/BIC codes being rejected.
  - [dev.to](https://dev.to/klukyanov/garmin-watch-faces-the-market-the-prices-and-how-developers-actually-earn-1g9c); [Garmin dev agreement](https://developer.garmin.com/downloads/connect-iq/sdks/agreement.html); [late-payment thread](https://forums.garmin.com/developer/connect-iq/f/merchant-onboarding/398212/garmin-doesn-t-pay-developer-monies-on-time); ["getting paid is not" thread](https://forums.garmin.com/developer/connect-iq/f/discussion/436946/earning-money-on-connect-iq-is-easy-actually-getting-paid-is-not); [Wise thread](https://forums.garmin.com/developer/connect-iq/f/connect-iq-web-store/437077/merchant-onboarding-blocked-valid-wise-swift-bic-rejected/2035535)
- **Refunds and trials:**
  - A forum post quoting a Garmin post says buyers have 48 hours to request a refund (unverified).
  - Garmin's best-practices guidance says apps with a trial period should show the remaining trial time, and suggests showing it at startup for watch faces. This means developers build trials themselves.
  - [Garmin best practices](https://forums.garmin.com/developer/connect-iq/b/news-announcements/posts/tips-for-monetizing-your-apps); [merchant questions thread](https://forums.garmin.com/developer/connect-iq/f/connect-iq-web-store/405223/new-merchant-questions---download-and-sales-reports-and-tokens)
- **Device limits:**
  - Natively monetized apps run only on devices with Connect IQ 3.4 or newer, so older watches such as the FR945 are excluded.
  - Developers can migrate existing buyers from outside payment systems using promo codes.
  - [dev.to](https://dev.to/klukyanov/garmin-watch-faces-the-market-the-prices-and-how-developers-actually-earn-1g9c); [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/discussion/426202/connect-iq-monetization-system-vs-own-payment-system---increase-in-sales/1995338); [Garmin Rumors](https://garminrumors.com/garmin-finally-enables-premium-app-purchases-in-connect-iq-store/)

### Inferences
- At a $1.99–$4.99 price, a developer nets roughly $1.70–$4.25 per sale after the 15% cut, before DST and FX deductions (blog estimate, not reported data). Breaking even on the $100 fee takes about 25–60 sales a year.
- Norway is EEA but not EU, so it is unclear whether Norwegian entities count under "most of the EU". This needs direct confirmation from Garmin. If Norway is excluded, a Norwegian developer would need KiezelPay or their own unlock system, or an entity in an eligible country (inference).

### Gaps
- Full buyer-country list and exact price-tier table: the developer.garmin.com pages could not be fetched.
- Official refund window: only a forum report of 48 hours.
- Official payout threshold: $10 per a blog, $100 per a forum guess. These conflict.
- Whether Norway, Iceland or other non-EU EEA countries can sell: no source found.

## 2. Earlier and alternative monetization (KiezelPay, unlock codes, subscriptions, donations, freemium); how notable apps monetize

### Takeaway
Before August 2024, every Connect IQ app was free to download. Developers monetized through third-party unlocks (mostly KiezelPay), their own unlock codes, donations, or by using the watch app as a companion to an external subscription service. These models still exist alongside native payments, and are still needed in countries Garmin's merchant program does not cover.

### Cited Findings
- **Before native payments:** All apps were free to download. Some required payment through a third-party platform to unlock features, and others asked for voluntary donations after install. — [Notebookcheck](https://www.notebookcheck.net/Garmin-announces-premium-watch-faces-and-GoPro-Camera-Control-app.871893.0.html); [Android Central](https://www.androidcentral.com/wearables/garmin-connect-iq-adds-garmin-pay-premium-watch-faces)
- **KiezelPay:**
  - Started on Pebble in 2016 and became the de facto unlock processor on Connect IQ.
  - One forum poster describes KiezelPay as the legal seller of record to the end user (a user's characterization).
  - Developers still use it where Garmin merchant onboarding isn't available, for example in Japan ($2.49 Pro data field).
  - Some listings charge as little as $1 through it.
  - [Pebble dev blog 2016](https://developer.repebble.com/blog/2016/04/06/KiezelPay/); [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/discussion/439822/paid-ciq-apps); [Japan showcase](https://forums.garmin.com/developer/connect-iq/f/showcase/444450/4-apps-built-solo-from-japan-aurum-cairn-cairn-pro-overwatch); [Connect IQ listing](https://apps.garmin.com/apps/53d39aa9-8425-4603-9398-613e56935429); [GDCSoft KiezelPay activation guide](https://www.gdcsoft.com/garmin/kzl)
- **Own unlock-code systems:**
  - A data field runs as a full trial for five days, then shows a code and asks the user to make a one-time web payment.
  - Other developers sell lifetime licenses activated with a code from the watch, or email-based unlock codes entered in the face's settings.
  - Dedicated unlock sites exist (unlock.lwlwlw.net, pay-to-use.com).
  - [Connect IQ data field listing](https://apps.garmin.com/en-US/apps/a6b35745-d505-4798-a204-a1b8e4aedfd1); [fbbbrown help](https://www.fbbbrown.com/garmin-connect-iq/help-faq/); [lwlwlw](https://unlock.lwlwlw.net/); [PayToUse](https://pay-to-use.com/?locale=en_US)
- **Cost comparison (developer's own tally):**
  - Garmin native: $100/yr plus 15%.
  - Own website with a payment provider: about $24/yr plus about 7.7% per sale.
  - [search summary of the5krunner / Garmin forum](https://the5krunner.com/2026/12/06/connect-iq-sales-drop/)
- **Mix of sales channels:** One developer running both channels says only about 5% of sales come through one route, but the post is ambiguous about which. The developer suggests the cause may be purchase friction or older devices being excluded. — [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/discussion/426202/connect-iq-monetization-system-vs-own-payment-system---increase-in-sales/1995338)
- **dwMap (dynamicWatch):** The app is free on Connect IQ. dynamicWatch Premium costs $9.99/year or $29.99 one-time ("Endless") and is linked through a code at ciq.app/link. — [dynamic.watch/premium](https://dynamic.watch/premium); [Connect IQ listing](https://apps.garmin.com/en-GB/apps/2750f280-82f4-4f21-a32c-57acc7ce4870)
- **Stryd:**
  - The Stryd Workout app is free on Connect IQ (50K+ downloads).
  - Stryd earns from pod hardware and a membership for power-based plans and analytics (2021 review; current terms unverified).
  - In Dec 2026 Stryd added heart-rate straps.
  - [Connect IQ listing](https://apps.garmin.com/en-US/apps/1df63e9d-f886-4541-b188-2406a3bf5be0); [the5krunner 2020](https://the5krunner.com/2020/10/06/stryd-training-service-membership/); [the5krunner Dec 2026](https://the5krunner.com/2026/12/10/stryd-heart-rate-monitor/)
- **Garmin's own premium:**
  - Garmin Connect+ launched in March 2025 at $6.99/month or $69.99/year in the US, with a 30-day trial.
  - Canadian pricing is C$9.99/month or C$99.99/year.
  - It offers AI "Active Intelligence", a performance dashboard and LiveTrack extras.
  - A March 2026 expansion was reported as "bad news" for third-party strength apps, because Garmin now competes with them.
  - [Tom's Guide](https://www.tomsguide.com/wellness/smartwatches/garmin-launches-a-paywall-here-are-all-the-premium-connect-features-that-will-cost-you-usd6-99-a-month); [DC Rainmaker](https://dcrainmaker.com/2025/03/garmin-connect-plus-subscription-walkthrough.html); [iPhoneinCanada](https://www.iphoneincanada.ca/2025/03/27/garmin-connect-canadian-pricing/); [the5krunner Mar 2026](https://the5krunner.com/2026/03/24/garmin-connect-plus-strength-apps/)
- **Garmin's "Face It" and a counter-trend developer:**
  - Garmin's free first-party Face It is a top watch face by lifetime downloads.
  - In 2026 the5krunner profiled "RiversideArt: Eighteen Garmin Apps Built Against the Subscription Tide", a developer selling one-time apps.
  - [the5krunner Oct 2026](https://the5krunner.com/2026/11/02/goals-tops-garmins-watch-face-chart-for-october/); [the5krunner Jul 2026](https://the5krunner.com/2026/07/16/riversideart-garmin-apps-no-subscription/)

### Inferences
- Serious data or service businesses (Stryd, dynamicWatch, and by analogy HRV4Training) treat the watch app as a free front end. They charge off-store through hardware or subscriptions, which avoids Garmin's cut and device limits. Native Connect IQ payments mostly serve one-time purchases of watch faces and small utilities.

### Gaps
- KiezelPay's fee schedule: no result returned its pricing page.
- How Klimat, HRV4Training, Crystal, Breadcrumb and specific hike or ski apps monetize: searches returned nothing usable.
- A Garmin forum showcase post titled "I Monetized My Ski App, Here's What Happened" exists ([link](https://forums.garmin.com/developer/connect-iq/f/showcase/430838/i-monetized-my-ski-app-here-s-what-happened/2024383)), but its numbers were not in the snippets.

## 3. Top paid watch faces/apps, install counts and reported developer revenue

### Takeaway
Hard revenue numbers are scarce. The most concrete data point: one seller made over 950 sales in September 2026 and 420 in October 2026. At about $1.70–$4.25 net per sale, that implies roughly $700–$4,000 a month (estimate). By November 2026 paid faces held 8 of the top 10 chart positions. Watch-face supply is extremely concentrated and was flooded in late 2026.

### Cited Findings
- **Chart position:**
  - Goals, a $1.99 watch face, was #1 on the Connect IQ Store at the end of October 2026, ahead of Garmin's own Face It.
  - The store ranks by recent installs, not lifetime totals.
  - In November 2026 paid faces took 8 of the top 10 places.
  - [the5krunner Oct 2026](https://the5krunner.com/2026/11/02/goals-tops-garmins-watch-face-chart-for-october/); [the5krunner Nov 2026 chart](https://the5krunner.com/2026/12/02/top-garmin-watch-faces-apps-november-2026/)
- **Sales drop:** One seller fell from over 950 sales in September 2026 to 420 in October 2026. Other developers reported roughly halved sales. — [the5krunner, 6 Dec 2026](https://the5krunner.com/2026/12/06/connect-iq-sales-drop/); [Deep Dive Digest #37](https://the5krunner.com/2026/12/09/deep-dive-digest-37-connect-iq-sales-halve-modular-watches-arrive-coros-prices-vertix-4-to-fail/)
- **Downloads vs sales:** One developer recorded more than 20 downloads of a design but only 2 sales. Another saw 9 installs but 6 sales, because updates count as downloads. — [Gadgets & Wearables, 9 Dec 2026](https://gadgetsandwearables.com/2026/12/09/garmin-connect-iq-store-search-sales-problems/); [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/discussion/426202/connect-iq-monetization-system-vs-own-payment-system---increase-in-sales/1995338)
- **Supply concentration:**
  - About 51,079 watch faces were counted in a 28 Oct 2026 crawl. Another developer (LitDev) counted 58,742 a day later.
  - 45 accounts, about 2.4% of developers, own 30,386 faces, about 60%.
  - One account published 375 faces in a single day.
  - One account held 24 of the 120 "Hot & Fresh" slots with a single layout in 12 animal versions.
  - 7,498 new faces appeared in two months, many made with AI or automation.
  - [the5krunner, 10 Dec 2026](https://the5krunner.com/2026/12/10/garmin-watch-face-flood/); [iDevice](https://idevice.com/paid-garmin-watch-faces-went-missing-from-store-search-on-half-the-devices-a); [Gadgets & Wearables](https://gadgetsandwearables.com/2026/12/09/garmin-connect-iq-store-search-sales-problems/)
- **AI-built faces:** the5krunner published a guide to making a Garmin watch face with Claude without coding (Nov 2026), which lowers the barrier further. — [the5krunner](https://the5krunner.com/2026/11/18/garmin-matrix-watch-face/)
- **Indie example:** Stash Digitale draws its faces in code. A niche data-rich face, 9mo Metrics Chart+ (nine-month training trends, AMOLED), was featured in Dec 2026. — [the5krunner](https://the5krunner.com/2026/11/18/stash-digitale-watch-faces/); [the5krunner](https://the5krunner.com/2026/12/13/9mo-metrics-chart-plus-garmin-amoled/)
- **Niche app income:** A paid-app developer described sales as "reasonable in the context of the niche" and worth the $100 fee, but gave no figure. — [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/discussion/426202/connect-iq-monetization-system-vs-own-payment-system---increase-in-sales/1995338)
- **Download counts:** The public store rounds downloads to buckets (100+, 1K+, 10K+, 50K+…). Developers complain that detailed statistics were removed. — [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/discussion/380116/ciq-store-website-app-download-numbers-now-rounded-to-nearest-power-of-10-e-g-100-1k-10k-10m/1812738)

### Inferences
- Estimate: a top-tier paid watch-face seller in 2026 probably earns low thousands of USD a month at peak. This is derived from the 950-sales anecdote times $1.70–$4.25 net, and is not reported revenue.
- No public developer reports a six-figure Connect IQ income. That suggests Connect IQ watch faces are a side income, not a large business, though data is thin.

### Gaps
- No public revenue or install numbers for named top paid faces, no Reddit income posts surfaced, and no DC Rainmaker earnings coverage found.
- The November 2026 top-10 entries were not in the snippets.

## 4. Market size: Garmin users, segment revenue, Connect IQ install base

### Takeaway
In FY2025 Garmin's Fitness segment brought in about $2.36B (+33%) and Outdoor about $2.05B (+5%), out of $7.25B total. Garmin guides to about $7.9B for 2026. There is no official active-user figure. The best estimate is about 45M active Garmin Connect users (May 2026, third-party model), against 320M cumulative device shipments.

### Cited Findings
- **FY2025 segment results:**
  - Fitness revenue was about $2.36B, up 33%, with operating income of $726M (up 50%).
  - Outdoor revenue was about $2.05B, up 5%, driven by adventure watches, with operating income of $690M (34% margin).
  - Total revenue was $7.25B, up 15%.
  - 2026 guidance is about $7.9B (up about 9%), and Garmin will no longer give segment targets.
  - [Garmin Q4 2025 press release](https://www8.garmin.com/aboutGarmin/invRelations/reports/2025_Q4_Earnings_Press_Release.pdf); [Garmin 2025 10-K](https://www8.garmin.com/aboutGarmin/invRelations/reports/2025_Form_10-K.pdf); [Motley Fool transcript](https://www.fool.com/earnings/call-transcripts/2026/02/18/garmin-grmn-q4-2025-earnings-transcript/)
- **Active users (estimate):** About 45M active Garmin Connect users (range 42–49M) as of May 2026. This is a modeled third-party estimate. The older "35M" figure from 2021 looks like marketing copy. Cumulative shipments reached 320M by February 2026. — [the5krunner, May 2026](https://the5krunner.com/2026/05/01/garmin-connect-users-2026/)
- **Garmin's own data report:** Garmin's 2025 Connect data report cites "tens of millions" of watches but gives no user count. — [Garmin blog](https://www.garmin.com/en-US/blog/general/2025-garmin-connect-data-report/)
- **Android installs:** The Connect IQ Store and Garmin Connect apps have more than 10M Android installs (AppBrain estimate). — [AppBrain](https://www.appbrain.com/dev/Garmin/)

### Inferences
- The addressable market for paid Connect IQ apps is smaller than 45M. It is limited to Connect IQ 3.4+ devices, users in supported purchase countries, and users who actually browse the store (inference).

### Gaps
- No official Connect IQ figures for developers, apps, total installs or paid-buyer counts.
- No Fenix or Forerunner unit numbers.
- No Garmin data for Norway or the Nordics.

## 5. Saturated vs. underserved categories; developer complaints

### Takeaway
Watch faces are badly saturated, with AI-generated clones, concentrated supply and halved sales in late 2026. Utility, data-field and niche sports apps with real data value look less crowded but face memory and device limits. The main complaints are broken or unreliable search, review backlogs, thin analytics and payout problems.

### Cited Findings
- **Watch-face flood:** 7,498 new faces in two months, with near-identical colour or theme variants filling "Hot & Fresh". — [the5krunner](https://the5krunner.com/2026/12/10/garmin-watch-face-flood/)
- **Search bug:** Paid listings appeared for only 57 of 115 devices tested in public search. Garmin "acknowledged" the bug reports but hasn't otherwise responded. — [Gadgets & Wearables](https://gadgetsandwearables.com/2026/12/09/garmin-connect-iq-store-search-sales-problems/); [iDevice](https://idevice.com/paid-garmin-watch-faces-went-missing-from-store-search-on-half-the-devices-a)
- **Review backlog:**
  - Reviews took up to 2 weeks against a promised 3 days, which Garmin blamed on an "enormous increase" in submissions.
  - Garmin's stated fix is to prioritize paying merchants.
  - Weeks of store delays were reported in October 2026.
  - [Garmin Rumors](https://garminrumors.com/connect-iq-reviews-are-taking-up-to-two-weeks/); [the5krunner Oct 2026](https://the5krunner.com/2026/10/16/connect-iq-store-delays/)
- **Copy policy:** Garmin tightened its watch-face policy, rejecting copies, in May 2025. — [the5krunner](https://the5krunner.com/2025/05/29/garmin-stops-watchface-copies-what-impact-on-connect/); [Garmin Rumors](https://garminrumors.com/garmin-tightens-watch-face-policy-on-connectiq-store-dev-creations-rejected/)
- **Memory and fragmentation:**
  - fēnix 5 allows 92 kB for a watch face but only 28 kB for a data field.
  - Instinct 2X allows 96 kB per app.
  - The documented limits are inconsistent with actual behavior.
  - There is a 1 MB app-size limit.
  - Developers also cite a watchdog limit and no true debugger.
  - [Garmin blog](https://www.garmin.com/en-US/blog/developer/improve-your-app-performance/); [Garmin forum](https://forums.garmin.com/developer/connect-iq/i/bug-reports/holistic-review-of-ciq-limitations-for-large-applications); [Garmin forum 1MB](https://forums.garmin.com/developer/connect-iq/f/discussion/351458/why-is-there-a-1mb-limit-on-app-size-when-garmin-s-own-faq-says-the-limit-on-number-of-apps-users-can-install-is-to-account-for-additional-data-apps-use)
- **Developer sentiment:**
  - Forum threads include "Is Connect IQ actively designed to discourage new developers?" (asking for real discovery, working review queues and communication) and "The painful journey of developing apps for Connect IQ".
  - A bug report asks for better review tools and analytics.
  - [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/connect-iq-web-store/445701/is-connect-iq-actively-designed-to-discourage-new-developers-an-honest-reality-check); [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/discussion/445676/the-painful-journey-of-developing-apps-for-connect-iq-garmin/2069733); [bug report](https://forums.garmin.com/developer/connect-iq/i/bug-reports/connect-iq-developers-need-better-review-tools-and-analytics)
- **Competition from Garmin:** Garmin's Connect+ expansion encroaches on third-party strength-training apps (March 2026). — [the5krunner](https://the5krunner.com/2026/03/24/garmin-connect-plus-strength-apps/)

### Inferences
- Generic watch faces are a race to the bottom. Defensible opportunities are more likely in data-rich or niche utilities: training analytics faces, navigation, sport-specific data fields such as ski or ultra, and companion apps to an off-watch service. The off-watch service lets the developer charge a subscription outside Garmin's store and outside its country limits (inference).
- Any category Garmin's own roadmap could absorb, such as strength or AI insights in Connect+, carries platform risk (inference).

### Gaps
- No systematic category-level sales data exists. Saturation evidence is limited to watch faces.
- Underserved categories are inferred, not measured.
