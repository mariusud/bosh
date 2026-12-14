# Hardware, sensor, accessory and deep-tech niches around the Garmin ecosystem

Research date: 14 December 2026. Network note: WebFetch could not reach developer.garmin.com or the5krunner.com (DNS blocked in this session). The Connect IQ API details below therefore come from search-result snippets of Garmin's docs and from Garmin developer-forum posts, not from a full read of the docs. Revenue figures for private companies are mostly third-party modelled estimates and are labelled as such.

## 1. Third-party sensors integrated with Garmin (ANT+/BLE + Connect IQ): business models, prices, revenues, funding

### Takeaway
The proven pattern is to sell hardware at a premium (€300–1,000+) through Garmin's Connect IQ (CIQ) store and ANT+/BLE ecosystem, then add a subscription ($10–20/month) for training analytics. These companies are small: typically fewer than 50 staff, under ~$20M raised, and revenue from single-digit millions to low tens of millions. A niche sensor with a CIQ data field can support a lean company but rarely a large one.

### Cited Findings
**Stryd (running power pod, USA)**
- Stryd 5.0 pod launched Oct 2025 at $349 without membership, up from $299. Membership went from $9.99 to $14.99 per month, or $129 per year, from 7 Nov 2025. — [Stryd help center](https://help.stryd.com/en/articles/12474550-faq-stryd-5-0-stryd-duo-5-0-adaptive-training-stryd-membership-price-update); [Stryd blog](https://blog.stryd.com/2025/10/07/introducing-stryd-5-0-stryd-duo-5-0-and-stryd-adaptive-training/)
- Estimate (blogger, not company data): about 400k–700k lifetime pods sold (midpoint ~500k), 150k–300k active users. Paying subscribers are uncertain; a 2% example works out to about 10k, and the author thinks the real number is likely higher. — [the5krunner, Jul 2026](https://the5krunner.com/2026/07/03/stryd-users-subscribers-estimate/)
- Funding and revenue figures conflict, and all are modelled. CB Insights says $670K raised (including a $0.25M PPP loan in 2020). Caplight says $2.48M. Revenue estimates run from $3.3M (Prospeo) to $10–25M (LeadIQ). Headcount is put at ~24–34. — [CB Insights](https://www.cbinsights.com/company/Stryd/financials); [Caplight](https://www.caplight.com/company/stryd); [Prospeo](https://prospeo.io/c/stryd-revenue); [LeadIQ](https://leadiq.com/c/stryd/5a1d8dac5400005900743464)

**Carv (digital ski coach, UK)**
- Carv is a sensor insert under the boot liner with an app that gives real-time audio coaching. It raised a $5.1M extension led by Hiro Capital in 2022, for $10.9M total at that point. Other databases say $19.37M (Caplight, listing a 2024 Series A) or $7.64M (CB Insights), so the figures conflict. — [tech.eu](https://tech.eu/2022/06/16/carv-carves-out-51-million-funding-to-give-skiing-lessons); [Caplight](https://www.caplight.com/company/getcarv); [CB Insights](https://www.cbinsights.com/company/carv/financials)
- Membership model since 2021: $199/yr plus $149 hardware at launch. I could not confirm current Carv 2 pricing. — [Carv blog](https://getcarv.com/blog/announcing-the-carv-membership)
- The hardware is sold near cost and the subscription is the business, which makes Carv the reference model for "IMU plus ML coaching." — inference from the pricing above

**CORE body temperature (greenteg, Switzerland)**
- greenteg (Zurich, founded 2009) makes heat-flux sensors. CORE is its consumer wearable, and CORE 2 (2025) clips to an HR strap and uses Nordic nRF52840 BLE. — [Nordic Semiconductor](https://www.nordicsemi.com/Nordic-news/2025/09/CORE-2-integrates-Nordic-nRF52840-to-deliver-real-time-performance-insights-to-athletes?lang=en)
- Raised CHF 10M for global expansion and R&D. No revenue found. — [Venture Kick](https://www.venturekick.ch/greenteg-raises-CHF-10-million-to-expand-global-reach-and-boost-RD-of-wearables)
- Its B2B heat-flux business (building physics, industrial) cross-subsidises the consumer product. — [greenteg](https://www.greenteg.com/en/cases/core-body-temperature-sensor)

**Tymewear (breathing strap, USA)**
- The VitalPro strap has an HR sensor in front and a strain-gauge breathing pod at the back. HR goes over standard ANT+/BLE. Breathing data reaches Garmin only through a CIQ data field over BLE, which is free (no subscription) and records to the FIT file. Garmin does not detect it as a native sensor. — [Tymewear CIQ app](https://apps.garmin.com/en-US/apps/7190365c-13f5-4789-ba3e-1f1feac42409); [Karl Etzel newsletter](https://karletzel.beehiiv.com/p/breathe-measure-tymewear-part-i)
- Apple Watch direct support arrived 20 Nov 2026 (app 1.5.9). Hammerhead users are asking for a Karoo extension. — [the5krunner](https://the5krunner.com/2026/11/30/quick-read-tymewear-apple-watch/); [Hammerhead forum](https://support.hammerhead.io/hc/en-us/community/posts/40392447693979/comments/42810614691867)
- Funding conflicts: one source says a $4M seed, CB Insights says $1.4M total. — [CB Insights](https://www.cbinsights.com/company/tyme-wear); [fundup](https://fundup.ai/recently-funded-startups/company/4f1d359dcb3b0886be7ce772113a6a98459863b4bac84614aa0699a3fcda7095/tyme-wear)

**Muscle oxygen (Moxy, Train.Red)**
- Moxy: 1-sensor bundle $879 / €949, 3-sensor bundle $2,537 / €2,949. Older bundles with Garmin watches cost $1,200 and up. — [SimpliFaster store](https://store.simplifaster.com/product/moxy-3-sensor-bundle/); [Aonach](https://aonach.xyz/products/moxy-1-sensor-bundle)
- Train.Red (NL): FYER 2.0 from €699, FYER PRO from €999, PLUS 2.0 from €1,999. — [the5krunner](https://the5krunner.com/2023/04/17/train-red-fyer-muscle-oxygen-sensor-discount/)
- A failure case: BSX Insight ran a trade-in when it exited consumer muscle oxygen. — [the5krunner](https://the5krunner.com/2017/10/18/bsx-insight-trade-in-muscle-oxygen-not-dead/); [DC Rainmaker](https://dcrainmaker.com/2017/10/offers-trade-insight.html)

**FORM smart swim goggles (Canada)**
- Garmin integration since 2020. Open-water HR and other data flow from the watch to the goggle head-up display. The link is one-way: Garmin swims import to FORM, but FORM swims do not export to Garmin Connect. — [Garmin blog](https://www.garmin.com/en-US/blog/fitness/swim-data-form-smart-swim-goggles/); [FORM support](https://support.formswim.com/hc/en-us/articles/21261088857875); [DC Rainmaker](https://dcrainmaker.com/2020/05/goggles-openwater-swimming.html)
- Hardware plus subscription for structured workouts: $179.99/yr or $14.99–19.99/mo (sources conflict). — [DC Rainmaker](https://dcrainmaker.com/2021/08/structured-workouts-goggles.html)

**Radar (Varia competitors)**
- Varia RTL515 lists at $199 (often ~$149). Varia RearVue 820 is ~$399.99. Magene L508 is $99 (launched at $129). Bryton Gardia R300L launched at $129. iGPSPORT SR mini has 160 m range. — [DC Rainmaker](https://dcrainmaker.com/2023/03/bryton-gardia-cycling.html); [ProCyclingUK](https://procyclinguk.com/magene-l508-radar-light-review-budget-radar-tech-with-pro-team-credibility/); [the5krunner best radar 2026](https://the5krunner.com/2026/11/24/best-bike-radar-2026/)
- Radars use the open ANT+ radar profile, so mixing brands works. A Wahoo TRACKR works on a Garmin Edge. Light control is less uniform: Garmin and Hammerhead support the ANT+ Lighting profile, Wahoo does not. — [the5krunner](https://the5krunner.com/best/best-cycling-products/best-bike-radar/)

**Ski sensors (other)**
- Snowcookie (Swiss/Polish): tiny funding (CB Insights $30K seed in 2017, with Intel Capital and Telluride VA named; an angel round in Dec 2020 with Bode Miller). It became the SKEO platform. — [CB Insights](https://www.cbinsights.com/company/snowcookie); [PR Newswire](https://prnewswire.com/news-releases/bode-miller-teams-up-with-snowcookie-sports-to-introduce-skeo-the-worlds-most-accessible-digital-ski-platform-301182535.html)
- PIQ Robot / Rossignol ski sensor: €149 at its 2015 launch. Retailer now lists it as "never available again." — [MacRumors](https://www.macrumors.com/2015/12/14/piq-rossignol-ski-sensor/); [Coolblue](https://www.coolblue.nl/en/product/788971/rossignol-piq-ski-sensor.html)

**Dog tracking**
- Garmin Astro 900 tracks up to 20 dogs at up to ~5 miles with 2.5 s updates. Garmin also sells Alpha LTE in EU markets. — [Garmin newsroom](https://www.garmin.com/en-US/newsroom/press-release/outdoor/2018-garmin-introduces-astro-900-gps-dog-tracking-system-for-canada-and-the-us/); [Notebookcheck](https://www.notebookcheck.net/New-Garmin-Alpha-LTE-GPS-tracker-arrives.772712.0.html)
- Fi Ultra is the first pet tracker on Starlink direct-to-cell (July 2026). — [The Next Web](https://thenextweb.com/news/fi-ultra-starlink-direct-to-cell-dog-collar)
- Nordic competitors are covered in section 5.

### Inferences
- Common monetisation stack: (1) hardware margin, (2) a free CIQ data field as the distribution and lock-in channel into Garmin users' FIT files, and (3) a $10–20/mo or ~$130–200/yr analytics or coaching subscription in the company's own app.
- Subscription take-rates appear low (Stryd example). Hardware still carries the P&L for most of these firms.
- Garmin is a frenemy. Radar shows that once a category is proven, Garmin's own product (Varia) and cheap Chinese ANT+ clones (Magene, iGPSPORT) compress prices to ~$99–199. The most defensible products are ones Garmin is unlikely to build: niche physiology (breathing, core temp, SmO2), sport-specific biomechanics (skiing), and B2B or pro tooling.
- Multi-platform support (Apple Watch, Karoo, COROS) is becoming necessary to reduce dependence on Garmin, as Tymewear and Stryd show.

### Gaps
- No verified revenue for Stryd, Carv, CORE, Tymewear, FORM, Moxy or Train.Red. Every figure is a modelled estimate.
- Not researched for lack of budget: Lumos/Kask helmets, tyre pressure (e.g. Quarq TyreWiz, SRAM AXS), golf sensors (Garmin Approach CT10 vs Arccos), rowing (e.g. NK, Rp3), shooting/biathlon sensors.
- Current Carv 2 pricing and subscriber numbers were not found.

## 2. Accessory niches (straps, mounts, chargers, screen protectors; Etsy/Amazon sellers)

### Takeaway
I found no reliable Garmin-specific accessory revenue data. Market-research figures for "smartwatch bands" range from ~$1.7B to ~$7–8.7B depending on scope, which shows how loosely the category is defined. Garmin-specific accessories are a long-tail, low-moat Amazon/Etsy business.

### Cited Findings
- Statista projected the smart bands market, including accessories, at US$8.65bn revenue in 2024. — [Statista](https://statista.com/outlook/hmo/digital-health/digital-fitness-well-being/fitness-trackers/smart-bands/worldwide)
- One report values the smartwatch band market at USD 7.30bn (2023), rising to USD 13.15bn by 2030. — [MarketResearch.com / 360iResearch](https://www.marketresearch.com/360iResearch-v4164/Smart-Watch-Band-Material-Type-35925596)
- Fortune Business Insights puts the smart band market at USD 1.70bn in 2026, rising to 2.51bn by 2034. This counts devices rather than straps, so the scope differs. — [Fortune Business Insights](https://www.fortunebusinessinsights.com/smart-band-market-119608)
- Smartwatches made up 60.39% of 2025 smart-wearable revenue, and Garmin is named among the leading brands. — [Mordor Intelligence](https://www.mordorintelligence.com/industry-reports/smart-wearables-market)

### Inferences
- Estimate: Garmin's QuickFit 20/22/26 mm and standard pin bands are commodity items, so the strap, charger-cable and screen-protector segment is crowded with Chinese OEMs. A small Norwegian entrant's edge would have to come from design or brand (premium titanium or leather bands, Nordic outdoor branding), niche function (dog-handler, hunting or sailing mounts, bike/ski-pole mounts), or bundling with a software or sensor product. Raw volume is not a viable edge.
- Accessories are better as an add-on revenue line for a sensor company (mounts, clips, straps) than as a standalone deep-tech play for someone with robotics and ML skills.

### Gaps
- No Amazon or Etsy seller revenue data for Garmin accessories. Jungle Scout or Helium10-type data would be needed and was not accessible.
- No size figure for the mount market (e.g. K-Edge, Garmin's own mounts).

## 3. How these companies use Connect IQ (data fields, FIT developer fields, companion apps)

### Takeaway
The standard integration is a CIQ data field (sometimes a device app) that pairs with a proprietary BLE sensor, shows live metrics, and writes them into the activity FIT file as developer fields through `FitContributor`. A companion phone or web app then does deeper analytics behind a subscription. The binding constraints are limits on developer-field count and on how many CIQ data fields can run at once.

### Cited Findings
- Tymewear is the archetype. A free CIQ data field connects the proprietary breathing sensor over BLE (bypassing Garmin's native sensor pairing) and records its data into the FIT file. Deeper analysis happens in the Tymewear app or platform. — [Garmin CIQ store](https://apps.garmin.com/en-US/apps/7190365c-13f5-4789-ba3e-1f1feac42409); [Karl Etzel](https://karletzel.beehiiv.com/p/breathe-measure-tymewear-part-i)
- Community reports put the per-activity developer-field cap at historically ~16 fields (watches), shared across all CIQ apps in the activity. Creating a 17th field throws an uncatchable "System Error." The limit is firmware- and device-dependent. — [Garmin forum: FitContributor field limit](https://forums.garmin.com/developer/connect-iq/f/discussion/353373/fitcontributor-field-limit); [Garmin forum: limit across data fields](https://forums.garmin.com/developer/connect-iq/f/discussion/6104/limit-in-total-number-of-fit-contributors-on-multiple-data-fields)
- fēnix 8 users report that only 2 third-party CIQ data fields can run per activity, not the 4 they expected. — [Garmin forum, fēnix 8](https://forums.garmin.com/outdoor-recreation/outdoor-recreation/f/fenix-8-series/416684/third-party-data-field-limit-is-2-not-4/1952886)
- FORM's integration with Garmin is a firmware-level partnership, not CIQ, and is one-directional. — [Garmin blog](https://www.garmin.com/en-US/blog/?p=30004); [FORM support](https://support.formswim.com/hc/en-us/articles/21261088857875)
- Open ANT+ profiles (radar, lights, power) let accessories work natively with no CIQ at all. — [the5krunner](https://the5krunner.com/best/best-cycling-products/best-bike-radar/)

### Inferences
- The 2-field and ~16-developer-field limits make a slot on the user's watch scarce. A sensor company is competing with Stryd and others for those slots. One rich data field, or a full device app for sport-specific modes (skiing, dog tracking), is better than several small fields.
- Using a standard ANT+ profile where one exists gives zero-friction compatibility, but the commoditisation risk shown with radars comes with it.

### Gaps
- Could not read the official FitContributor docs (developer.garmin.com blocked) to confirm byte or field limits.

## 4. Deep-tech ideas and raw IMU / high-rate sensor access in Connect IQ (fēnix 8 limits)

### Takeaway
Connect IQ exposes raw accelerometer, gyroscope and magnetometer data through `Sensor.registerSensorDataListener` in batches (period up to 4 s). The rate is device-dependent and must be queried with `getMaxSampleRate()` or `getMaxSampleRateForSensorType()`. Developers report 25 Hz historically and up to 50 Hz on fēnix 7 with SDK 6.3+. No 100 Hz figure or fēnix 8-specific figure was found. That is enough for coarse ML (activity and technique classification, turn detection) but marginal for high-fidelity biomechanics. For serious ski or dog analytics, a dedicated external IMU with the watch as display and logger (the Carv model) remains the stronger architecture.

### Cited Findings
- `registerSensorDataListener` options: `:period` in seconds with a maximum of 4 s, and `:sampleRate` in Hz. Garmin's docs tell developers to use `Sensor.getMaxSampleRate()` instead of hard-coding a rate. The callback fires once per period with period × rate samples. — [Garmin CIQ Sensors docs (snippet)](https://developer.garmin.com/connect-iq/core-topics/sensors); [Toybox.Sensor API](https://developer.garmin.com/connect-iq/api-docs/Toybox/Sensor.html); [forum: period vs samplerate](https://forums.garmin.com/developer/connect-iq/f/discussion/359880/period-vs-samplerate-in-sensor-registersensordatalistener)
- A developer reports accelerometer callbacks at 50 Hz on fēnix 7 using the "new higher rate capability in SDK 6.3.x." A gyro example used a max rate of 25. — [Garmin forum: high-rate accel](https://forums.garmin.com/developer/connect-iq/f/discussion/361135/need-help-with-high-rate-accel-via-registersensordatalistener/1735365)
- `getMaxSampleRateForSensorType()` exists for per-sensor maximums. — [Toybox.Sensor API](https://developer.garmin.com/connect-iq/api-docs/Toybox/Sensor.html)
- `SensorLogging.SensorLogger` writes accel, gyro and magnetometer data to the FIT file but "always records at a standard rate" for simulator playback, whatever rate is requested. Developers report 25 Hz logging on Epix Gen 2 with SDK 6.2.2, broken in SDK 6.3.0/6.3.1. — [Garmin forum: save high-frequency data](https://forums.garmin.com/developer/connect-iq/f/discussion/353139/save-high-frequency-accelerometer-and-gyroscope-data-to-fit-file); [forum: 25 Hz to FIT](https://forums.garmin.com/developer/connect-iq/f/discussion/323381/save-accel-data-25hz-to-fit-file)
- Accelerometer data reportedly rolls over or clips at about 10 g. — [Garmin forum bug report](https://forums.garmin.com/developer/connect-iq/i/bug-reports/accelerometer-data-range-and-value-roll-over-at-acceleration-10g)
- Gyroscope returns null on vívoactive 5. Availability varies by model. — [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/discussion/427901/vivoactive-5-gyroscope/1997252)
- Recent developer work on SensorLogger FIT motion semantics (calibrated axes, session-clock mapping) on fēnix 7X shows active use of this pipeline. — [Garmin forum](https://forums.garmin.com/developer/connect-iq/f/discussion/445706/sensorlogger-fit-motion-semantics-on-fenix-7x-calibrated-axes-and-session-clock-mapping)
- Open-source raw logger exists: cedric-dufour/connectiq-app-rawlogger. — [GitHub](https://github.com/cedric-dufour/connectiq-app-rawlogger)
- Academic basis for IMU ski-technique ML: SINTEF and NTNU detected classic cross-country sub-techniques with 7 IMUs at 99–100% sensitivity. A 2-IMU (arm plus chest) neural network reached 93.9% accuracy. Madshus is working with NTNU and SINTEF on sensor-based ski tailoring. — [SINTEF](https://www.sintef.no/en/latest-news/researchers-are-helping-elite-skiers-to-hone-their-performance); [SINTEF publication](https://www.sintef.no/en/publications/publication/1534305); [Chalmers ML skiing paper](https://www.cse.chalmers.se/~jomoa/papers/MLskiingNAIS2019.pdf)

### Inferences
- Deep-tech opportunities that fit robotics, SLAM, GNSS/IMU, CV and ML skills (my assessment, not sourced):
  1. **Cross-country and alpine ski-technique analytics.** Wrist IMU at 25–50 Hz plus GNSS for sub-technique classification, cycle rate and asymmetry. This could later extend to pole or boot IMUs over BLE (the Skisens and Carv model). Nordic market depth and SINTEF/NTNU research make Norway a natural base.
  2. **Avalanche-terrain and backcountry analytics.** Fuse GNSS tracks with DEM slope, aspect and ATES maps, and avalanche bulletins (e.g. Varsom in Norway). Mostly server-side, since the watch only records. Liability risk is high, so position it as education or post-trip review.
  3. **Hunting-dog analytics.** Process collar GNSS tracks (Astro/Alpha, Tracker, Ultracom) to classify behaviour (search, point, bay, chase) and model terrain effects on VHF range. Garmin's dog-track data is not exposed to CIQ in an obvious way, so this would likely need export or partner access. That is unverified.
  4. **Sailing and paddling.** High-rate GNSS plus IMU heel and pitch analytics, for which an external sensor is likely needed.
  5. **Post-hoc FIT analytics SaaS.** ML on watch-recorded IMU developer fields, in the cloud. This avoids watch compute and memory limits.
- Because of the ~10 g clipping and the 25–50 Hz rate cap, impact or vibration-heavy tasks (ski chatter, landings) need external sensors.

### Gaps
- No confirmed fēnix 8 maximum sample rate. It should be tested on hardware with `getMaxSampleRateForSensorType()`. The forum thread about raw accel and gyro access on Forerunner 965 was not read in full.
- Garmin docs could not be fetched, so the exact SDK version adding higher rates and the list of supported devices are unconfirmed.
- Memory and CPU limits for on-watch ML (CIQ app memory budgets on fēnix 8) were not researched.

## 5. Norwegian/Nordic hardware startups in this space and their financials

### Takeaway
The strongest Nordic incumbent is in hunting-dog tracking: Finland's Tracker Oy (~€13–14M turnover in 2022), now part of the Natlink hunting-tech group (>€20M combined sales). Norway has consumer pet-tracker players (Lildog, Telenor/DyreID's Mitt Spor) and strong ski-research ecosystems (SINTEF, NTNU, Madshus), but no clear venture-scale Garmin-ecosystem sensor startup surfaced. That may be a gap worth exploring.

### Cited Findings
- **Tracker Oy (Kempele, Finland, founded 1977):** leading Scandinavian GPS dog-tracking maker. It merged with Ultracom Oy on 1 Jan 2022, keeping both product lines. Turnover was about €13M (another company page says ~€14M) in 2022, with about 40 employees. — [Tracker company page](https://tracker.fi/en/company/); [merger notice](https://tracker.fi/en/ultracom-oy-and-tracker-oy-will-merge-into-one-company/)
- **Natlink:** Open Air Group formed it as "the largest hunting tech company in the Nordics," combining Tracker, WeHunt and Burrel, with combined sales above €20M. — [Mynewsdesk press release](https://www.mynewsdesk.com/se/natlink/pressreleases/open-air-group-launches-natlink-the-largest-hunting-tech-company-in-the-nordics-3308364?site=se)
- The Ultracom R10 Hybrid uses both cellular and VHF radio, which matters in the Nordic backcountry where coverage is patchy. This is the direct competitor to Garmin Alpha/Astro. — [Varuste.net](https://varuste.net/en/p119218/ultracom-r10-hybrid)
- **Lildog AS (Norway, org no. 918 836 225, founded 2017):** consumer GPS and activity tracker for dogs, and owner of the Lildog and Lilcat brands. A third-party profile gives ~NOK 5.5M revenue and 14 employees, year unspecified. It published a national prospectus in July 2025 (crowdfunding or share issue). — [Funnelfeedr](https://funnelfeedr.com/da/company/no/lildog-as-918836225); [Lildog prospectus PDF](https://cdn.shopify.com/s/files/1/0736/9064/4701/files/Nasjonalt_prospekt_lildog_0da816ec-2ac4-4463-8146-6a475eb4dd8a.pdf)
- **Mitt Spor (Norway):** Telenor Amp invested NOK 25M as majority owner, with DyreID (owned by the Norwegian Veterinary Association) as minority owner. More than 1.2M Norwegians live with dogs. — [Mobile World Live](https://www.mobileworldlive.com/telenor/telenor-unleashes-pet-project/)
- **Skisens AB (Gothenburg, Sweden):** a Chalmers spin-off making a cross-country skiing power meter in pole grips (load cells, IMUs, wireless). — [F4 Fund](https://f4.fund/startups/skisens); [Chalmers thesis](https://odr.chalmers.se/bitstreams/6a2ea506-b67e-4f49-ba57-ded8c2903c49/download)
- **Madshus (Norway)** works with NTNU and SINTEF on sensor technology for ski tailoring. — [SINTEF](https://www.sintef.no/en/latest-news/researchers-are-helping-elite-skiers-to-hone-their-performance)

### Inferences
- Nordic hunting-dog tracking is a proven niche worth roughly €10–20M+ per leading player. It is defended by VHF licensing, rugged hardware and dealer networks, and Garmin Alpha is the main rival. A newcomer would more plausibly win through software or analytics on top (behaviour ML, terrain-aware VHF range prediction, team coordination) or through B2B partnerships, not a new collar.
- Cross-country skiing analytics is under-served commercially despite world-class Norwegian research. Skisens (Sweden) and Carv (alpine, UK) are the nearest comparables. A Norwegian wrist-IMU plus pole-sensor product with a CIQ app is a plausible gap. This is an estimate and unvalidated.

### Gaps
- No verified Proff.no financials for Lildog or other Norwegian firms; Proff pages were not returned by search.
- Nordic sailing sensor startups were not identified (searches were not run for lack of budget). Vakaros and similar are non-Nordic.
- Not covered: other Nordic dog-tracking firms (e.g. Swedish or Norwegian Dogtra distributors), Polar's sensor ecosystem as a competing platform, and Suunto (now Chinese-owned).
