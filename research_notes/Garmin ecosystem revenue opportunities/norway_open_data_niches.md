# Norway-specific open data and outdoor/transport niches for paid Garmin products

Research date: 2026-12-14. Method: web search (about 25 queries). WebFetch to apps.garmin.com failed (host not allowed in this session: "getaddrinfo ENOTFOUND"), so the Connect IQ (CIQ) Store listings below come from search-result snippets only. Prices, download counts and last-update dates of CIQ apps could not be checked directly. Anything marked "estimate" or "inference" is not sourced fact.

## 1. Cross-country ski trail grooming (Skisporet, Sweden, Finland)

### Takeaway
Norway has a well-loved live grooming service (Skisporet.no: about 1,400 GPS-tracked groomers and about 30,000 km of trails), but no public API was found. Its data is privately held (Brav AS / Skiforeningen ecosystem), so a Garmin product would need a data licence. I found no Connect IQ app that shows Nordic cross-country grooming status. That makes it an open gap, and the data access is the bottleneck. Sweden is split across municipalities, with no national source found. Finland has the open Lipas API, but it holds trail and facility data, not live grooming status (not verified).

### Cited Findings
- Skisporet app: grooming status is "continuously updated via computer networks and GPS positions from a total of 1,400 trail groomers". The app is published by Brav AS (contact skisporet@brav.com). The listing mentions no developer API. — [App Store: Skisporet](https://apps.apple.com/gb/app/skisporet/id404514360)
- Skisporet's help centre (Feb 2023): 1,400 vehicles with GPS live tracking and 30,366 km of ski tracks. — [Skisporet Zendesk](https://skisporet.zendesk.com/hc/en-150/articles/4417403570834-Production-of-ski-tracks-in-Norway-statistics)
- The Skisporet App Store listing says it shows live grooming status and weather for "over 600 ski resorts in Norway", with push notifications when favourite trails are groomed. — [App Store: Skisporet](https://apps.apple.com/ch/app/skisporet/id404514360)
- Competitor "Sporet" (Skiforeningen with Swix and Geodata) shows groomer positions moving on a map. Another app, "Skispor", takes its data from skispor.com. — [App Store: Sporet](https://apps.apple.com/no/app/sporet/id947402117?l=nb)
- Third-party traffic estimate: skisporet.no had about 17K search-traffic visits (Ahrefs, May 2025, estimate). It entered Similarweb's top-100 trending winter-sport sites in Dec 2024. — [Ahrefs](https://ahrefs.com/websites/skisporet.no); [Similarweb](https://similarweb.com/top-websites/sports/winter-sports/trending)
- Static trail geometry is open. The Geonorge/Kartverket "Hiking and outdoor recreation routes" (Turrutebasen) includes ski trails and is available as WMS/WFS. Data comes largely from reports by clubs and individuals via "Rett i kartet". OSM also has Norwegian ski trails tagged (piste:type=nordic, piste:grooming=classic/skating). — [Geonorge routes WFS](https://geonorge.no/geonetworktest/srv/api/records/882e96f2-94c9-4119-91ed-692a09adbcf9); [OSM No:Veileder skiløyper](https://wiki.openstreetmap.org/wiki/No:Veileder_skil%C3%B8yper)
- Connect IQ ski apps found are all for alpine resorts: Ski Pin (nearest run and lift), EM Snow, OTSnow (resort weather and conditions), Glidr (ski navigation). None covers Nordic grooming. — [OTSnow forum](https://forums.garmin.com/developer/connect-iq/f/showcase/328350/otsnow---ski-resort-weather-conditions-widget); [CIQ listing](https://apps.garmin.com/en-US/apps/c9b4bccb-deb7-4b02-bf7d-1bb1bbe0e3dd)
- Sweden: no national grooming source or "Skidspår" national app found. Grooming status is local. Skellefteå municipality runs a trail-status service with notifications in its "My Skellefteå" app. In Umeå, the "Skitrack" app lists tracks by last grooming time using data from nederberg.se. — [Skellefteå track status](https://skelleftea.se/en/invanare/startpage/see-and-do/outdoor-life/track-status); [App Store: Skitrack](https://apps.apple.com/app/id939195206)
- Finland: Lipas (University of Jyväskylä) is a nationwide public GIS of sport facilities and routes, with a REST API (lipas.fi/rest/) and open WMS/WFS. Some endpoints need HTTP Basic auth. Responses are GeoJSON in WGS84. — [JYU Lipas open interfaces](https://www.jyu.fi/fi/avoimet-rajapinnat-ja-ladattavat-lipas-aineistot); [GitHub lipas](https://github.com/lipas-liikuntapaikat/lipas)
- Skiing participation has declined in Norway according to SSB ("Skigåing har blitt mindre populært"). I did not read the figures in that article. — [SSB](https://www.ssb.no/kultur-og-fritid/artikler-og-publikasjoner/skigaing-har-blitt-mindre-populaert)

### Inferences
- A CIQ widget showing "time since last grooming" for nearby or favourite trails (with a glance and push notification), plus a data field showing grooming age while skiing, has no direct CIQ competitor that I could find. But it depends on a commercial data agreement with Brav/Skisporet. One option is to partner with or white-label for Skisporet (they already have the user base). A rev-share or B2B deal is more realistic than scraping.
- Without live data, a product could still sell offline Nordic trail maps (Turrutebasen + OSM) for Garmin devices. But Garmin's own TopoActive/Topo Pro Norway maps (see Garmin nb-NO Topo Pro page) and free OSM maps are competition.
- Finland and Sweden would each need separate integrations (Lipas; per-municipality feeds such as Skellefteå and nederberg.se). Nordic expansion is fragmented.

### Gaps
- No public documentation of a Skisporet API, and no licence terms. Whether Skisporet has a B2B data offering is unknown (contact Brav AS).
- No current Skisporet user or download numbers found (only traffic estimates).
- Could not confirm whether Lipas has live grooming status. Did not search Finnish commercial apps (e.g. city "latutilanne" services).
- Could not confirm the "Skidspår.se" site/API the brief names. No search results for it.

## 2. Avalanche (Varsom/NVE, regObs, steepness/susceptibility maps)

### Takeaway
Norway's avalanche forecasts (NVE/Varsom) and regObs observations are publicly accessible via api.nve.no / api01.nve.no and may be reused with attribution. At least one CIQ widget already shows Varsom plus Swedish forecasts, and the Alps are covered by "tAvalanche" apps. A paid product would therefore have to go beyond showing the danger level, for example route/terrain risk in the style of Skitourenguru combined with NVE steepness maps.

### Cited Findings
- regObs API: v5 is current and needs OAuth2 for posting observations. Production and test environments exist. Writes to production go live and feed the warning services. NVE runs regObs together with the Norwegian Public Roads Administration. — [api.nve.no/doc/regobs](https://api.nve.no/doc/regobs/)
- regObs terms allow reuse of data, with a request to link back to NVE services; data and maps are used at own risk. — [regObs terms of service](https://varsom.no/en/about/regobs/regobs-terms-of-service/)
- data.norge.no lists an NVE avalanche-warning dataset ("snøskredvarsler") pointing to api.nve.no/doc/snoeskredvarsel/ as the API overview. — [data.norge.no snøskredvarsler](https://data.norge.no/en/datasets/4797b809-7ad2-4c1a-8a18-8899673acb57/snoskredvarsler)
- NVE landslide-forecast endpoints on api01.nve.no ("All endpoints do not require authorization"). This supports the view that NVE warning APIs are open. — [varsom-landslide-client on libraries.io](https://libraries.io/pypi/varsom-landslide-client)
- Norwegian warnings follow EAWS standards, and NVE is an EAWS member. — [About the Norwegian Avalanche Warning Service](https://www.varsom.no/en/avalanches/avalanche-warnings/about-the-norwegian-avalanche-warning-service/)
- Existing CIQ app: an "Avalanche Forecast" widget shows the latest forecasts for chosen regions in Norway and Sweden (data from varsom.no and lavinprognoser.se), with timelines and avalanche problems. Price and maintenance status not verified. — [CIQ listing (via search)](https://apps.garmin.com/apps/35174bf3-b1da-4391-9426-70bcb210c292)
- Alpine CIQ apps: the "tAvalanche" series (AT/DE bulletin, Italy bulletin). "Ski Tour Avalanche Buddy" is listed as an invite-only tester build. — [CIQ tAvalanche](https://apps.garmin.com/en-US/apps/a95e0785-d3f6-4f7e-bbc4-1886e9f2318a); [CIQ listing](https://apps.garmin.com/apps/2d145a36-2bee-41cb-baf2-f00824a0af14)
- iOS competitors using Varsom data: the official Varsom app (NVE); "Skredvarsel" (third party, includes an Apple Watch version); open-source iVarsom on GitHub. — [App Store: Skredvarsel](https://apps.apple.com/app/id1613060787); [GitHub iVarsom](https://github.com/follesoe/iVarsom)
- Skitourenguru rates avalanche risk on popular routes twice daily (625 Swiss routes in an ISSW 2016 paper) using forecasts and terrain data. Users can rate their own route or GPX on skitourenguru.com/rating-view (ISSW 2024). No Skitourenguru CIQ app found. — [ISSW16](https://arc.lib.montana.edu/snow-science/objects/ISSW16_O19.04.pdf); [ISSW2024](https://arc.lib.montana.edu/snow-science/objects/ISSW2024_O11.9.pdf); [bluewin](https://www.bluewin.ch/en/news/skitourenguru-tool-helps-to-choose-safe-ski-touring-routes-li.3069477)
- A Suunto forum user argues it is not worth looking at avalanche terrain on a small watch; better to plan ahead and mark waypoints. — [Suunto forum](https://forum.suunto.com/post/183435)

### Inferences
- A free danger-level widget for Norway already exists, so a paid "Varsom on the wrist" app has weak pricing power. Better options: (a) a companion web/phone service that rates a planned GPX ski tour against today's Varsom forecast plus NVE steepness (bratthet) and avalanche-susceptibility (aktsomhet) layers, Skitourenguru-style for Norway, and pushes the route with risk-coded segments to the watch; (b) an in-activity data field that warns when slope is above 30 degrees, using a pre-loaded steepness raster or DEM.
- Liability: NVE and regObs disclaim risk ("at own risk"). A paid product giving route risk ratings carries reputational and possibly legal risk, which needs disclaimers.

### Gaps
- Did not verify the licence for NVE steepness/aktsomhet map layers (likely NLOD via Geonorge, but not confirmed), or whether they can be bulk-downloaded for offline watch use.
- Did not confirm the exact avalanche warning endpoint paths or whether an API key is needed (the HydAPI, separate from avalanche warnings, needs an API key per [hydapi.nve.no](https://hydapi.nve.no)).
- No data on the number of Norwegian ski tourers or Varsom app users.

## 3. Hunting (elg/hjort/rein, Hjorteviltregisteret, property boundaries)

### Takeaway
Norway has a large registered-hunter base: about 558,500 people in Jegerregisteret (2025–26), of whom about 172,000 paid the hunting fee in 2024–25, and moose hunting is a mass activity (about 26,600 moose shot in 2025–26). Hunters already pay subscriptions for dog tracking and hunting-team apps (Tracker/WeHunt, Jegerappen, Venator), and property boundary data (Matrikkelen Eiendomskart Teig) is open via WMS/WFS/REST. That makes a Garmin hunting-ground boundary/team product a credible paid niche. Garmin's own Alpha/Astro dog-tracking ecosystem is an adjacent competitor.

### Cited Findings
- 558,500 Norwegians were in Jegerregisteret at the end of hunting year 2025–26 (+1.4%; 16.9–17% women). — [SSB Registrerte jegere](https://www.ssb.no/jegerreg)
- 2024–25: 550,800 registered; only 171,740 paid the hunting fee (jegeravgift). Paying hunters fell 11% over two years. — [SSB: stor nedgang i betalende jegere](https://www.ssb.no/jord-skog-jakt-og-fiskeri/jakt/statistikk/registrerte-jegere/artikler/stor-nedgang-i-betalende-jegere); [jeger.no](https://www.jeger.no/jakt-og-samfunn/kraftig-nedgang-i-antall-jegere)
- SSB's "aktive jegere" statistics for 2025–26 have been postponed indefinitely. — [SSB aktive jegere](https://www.ssb.no/jord-skog-jakt-og-fiskeri/jakt/statistikk/aktive-jegere)
- Moose 2025–26 (preliminary, from Hjorteviltregisteret via SSB): 26,609 moose shot (+0.9%), 36,247 permitted, 73% felling rate. Trysil (629) and Steinkjer (560) are the top municipalities. — [SSB elgjakt](https://www.ssb.no/elgjakt)
- SSB also publishes red-deer (hjort) and wild-reindeer hunting statistics sourced from Hjorteviltregisteret. — [SSB hjortejakt](https://www.ssb.no/hjortejakt); [SSB villreinjakt](https://www.ssb.no/jord-skog-jakt-og-fiskeri/jakt/statistikk/villreinjakt)
- Property boundaries: "Matrikkelen – Eiendomskart Teig" is open, updated daily, delivered via WFS (GML), simple WMS and a REST API to find properties by position or cadastral number. The full MatrikkelAPI (SOAP) needs an agreement with Kartverket / Norge digitalt. Data may be incomplete or imprecise. — [data.norge.no Eiendomskart Teig](https://data.norge.no/en/datasets/6219fb0e-74eb-368b-8ba5-452b1a736220/matrikkelen-eiendomskart-teig); [Geonorge Cadastre WFS](https://geonorge.no/geonetworktest/srv/api/records/a9984104-30e3-4b00-8d1e-a86d118b2ee4)
- Paid hunting apps: a jeger.no guide says dog tracking and linking with other hunters requires a subscription, and needs mobile coverage. It cites a Norwegian hunting-team app at 259 NOK/year versus 799 NOK/year for Tracker (article date unclear). — [jeger.no: apper til jakta](https://www.jeger.no/jaktutstyr/disse-appene-er-smarte-a-ha-til-jakta)
- Tracker (Finland) app annual subscription €85.99 and 1-week licence €20.99. Tracker moves to a new app "WeHunt" (from Feb 2026), and purchases move to wehunt.app. — [Tracker store](https://tracker-gps.com/products/tracker-app-annual-subscription); [Tracker support (nb-NO)](https://support.tracker.fi/nb-NO/support/solutions/articles/151000213840-wehunt-x-ofte-stilte-spørsmal)
- Other apps: Jegerappen, Venator (team position sharing, own hunting map with Norwegian topo), HunterTracker, Pro Hunt, Tracker Moose/Deer. — [App Store: Jegerappen](https://apps.apple.com/us/app/id1349875211); [App Store: Venator](https://apps.apple.com/pl/app/venator/id1581826908?l=pl); [App Store: HunterTracker](https://apps.apple.com/no/app/huntertracker/id1313925891)

### Inferences
- An estimated 170,000 to 200,000 active (fee-paying) hunters in Norway is the realistic addressable base, not 558,000 registered. The willingness-to-pay benchmark is about 259 to 1,000 NOK/year (team apps up to Tracker/WeHunt).
- Product ideas: (a) a watch map/data field showing the "jaktvald"/property boundary and distance to the boundary, with an alert when crossing it (Teig open data + user-drawn vald polygons); (b) a team "post" (stand) map and shot logging that exports to Hjorteviltregisteret "sett og skutt" reporting. Mobile coverage limits for phone apps favour a watch/inReach-centric offline product.
- Garmin's own hunting ecosystem (Alpha handhelds, dog collars) and the Tracker/WeHunt hardware lock-in are the main competitive threats. Integrating with them, not competing on dog tracking, looks wiser.

### Gaps
- No public API found for Hjorteviltregisteret (reporting portal); not searched in depth.
- No current NOK prices for Mitt Jaktlag, Hunter, Jegerappen premium, or Garmin Alpha adoption among Norwegian hunters.
- No CIQ hunting-boundary app found or searched specifically.

## 4. Fishing (anglers, tides, sea level)

### Takeaway
Recreational fishing is very widespread in Norway (about 42% of those over 16 fished at least once in 2017, per SSB as cited in a thesis). Kartverket's tide and water-level API is free under CC BY 4.0. The fishing app market is dominated by global players (Fishbrain, not verified for Norway), and Garmin already offers tide widgets on its own devices, so tides alone are weak as a paid product.

### Cited Findings
- 42% of Norwegians over 16 went fishing at least once in 2017 (freshwater and saltwater), cited from SSB. This is described as the highest share in Europe (Kleiven 2018). Secondary source. — [NMBU master thesis 2018](https://static02.nmbu.no/mina/studier/moppgaver/2018-LibergAS.pdf)
- Fiskeridirektoratet/Opinion 2024 survey of people aged 18+ who fish recreationally in the sea (n=1,620). No national participation rate given. — [Fiskeridirektoratet/Opinion](https://www.fiskeridir.no/areal-og-miljo/handlingsplan-mot-marin-forsopling/_/attachment/inline/4a12a522-eb4d-4cb1-96a0-106efaf299e6:f130aa26558f34c4ac67f5360244bbbbf4f9e5f7/Marin%20Fors%C3%B8pling_Rapport_Fiskeridirektoratet_Opinion_060125.pdf)
- Kartverket water level and tides API: CC BY 4.0. Users are asked not to poll excessively. The host moved from api.sehavniva.no to vannstand.kartverket.no (protocol rev. June 2025). Contact tidevann@kartverket.no. — [Kartverket tidal and water-level data](https://kartverket.no/en/api-and-data); [API protocol June 2025](https://vannstand.kartverket.no/API%20for%20water%20level%20and%20tides%20-%20communication%20protocol_revJune2025.pdf); [Geonorge notice](https://register.geonorge.no/varsler/vannstand-api/2ede2455-47e0-49ff-9191-68f598429ab0)

### Inferences
- An estimated 1.5 to 2 million Norwegians fish at least occasionally (42% of about 4.5M adults over 16; rough estimate). But most are casual, so willingness to pay is low.
- A Norway-specific tide plus weather plus moon "bite time" CIQ widget built on Kartverket + MET data is cheap to build but has low defensibility. It could be a low-price one-off (e.g. 20 to 40 NOK) or part of a bundle.

### Gaps
- No data on Fishbrain or other fishing-app users in Norway. Did not check CIQ tide apps that already use Kartverket data. No Swedish or Finnish angler numbers gathered (Swedish HaV report exists: [HaV 2022:6](https://www.havochvatten.se/download/18.4ae3faf1809b8c6da6294c9/1652097684615/rapport-2022-6-fritidsfisket-i-sverige-2018-2020.pdf), not read).

## 5. Weather (MET Norway / Yr)

### Takeaway
MET Norway data is free under CC BY 4.0 (some products also NLOD). It requires attribution and an identifying User-Agent, and (per a Nov 2026 notice) minimum client-side caching. A free open-source Yr CIQ app already exists. Generic Yr weather is therefore not a paid product, though it can be an ingredient in niche apps.

### Cited Findings
- Requests must carry an identifying User-Agent (app or domain name, ideally contact info). Locationforecast/2.0 blocks missing or generic User-Agents. Using the example "MyTestApp" gives 403. — [api.met.no Terms of Service](https://api.met.no/doc/TermsOfService); [MET FAQ](https://docs.api.met.no/doc/FAQ)
- Data is licensed under CC BY 4.0 unless otherwise specified; some docs mention NLOD 2.0 as well. Attribution is required. — [MET License](https://docs.api.met.no/doc/License)
- A service notice says the terms were revised on 2026-11-05 to require minimum caching of 30 min for Nordic locations and 3 h elsewhere. Not confirmed in the terms text itself. The terms also say a human in authority must accept them before use. — [MET Terms of Service (developer.yr.no)](https://developer.yr.no/doc/TermsOfService); [api.met.no news](https://api.met.no/blog)
- Existing CIQ "Yr (Free Weather App)" by a community developer, free and open source. — [Garmin forum showcase](https://forums.garmin.com/developer/connect-iq/f/showcase/354930/app-widget-yr-free-weather-app)
- Global competitors on CIQ include Windy (for example its Garmin update). — [Windy article](https://www.windy.com/articles/43905)

### Inferences
- Commercial use is allowed (CC BY), so MET data can feed paid niche apps (ski wax and snow conditions, sea and wind for fishing and kayaking, avalanche weather) with attribution. A CIQ app should usually proxy through its own server to set the User-Agent, enforce caching and stay within rate limits.

### Gaps
- Not confirmed whether CIQ `makeWebRequest` lets you set a custom User-Agent header. Download counts for Yr CIQ apps unknown.

## 6. Public transport (Entur)

### Takeaway
Entur's Journey Planner (v3 GraphQL) is open under NLOD, needs no partnership, and asks for an ET-Client-Name header. Only small hobby CIQ apps exist for Norway (for example "Rekk", about 10 downloads). The niche is open but probably low willingness to pay. Transit-on-watch apps elsewhere are mostly free.

### Cited Findings
- Entur open services are available to everyone with no partnership agreement. Journey Planner is an Open Service under NLOD and requires the ET-Client-Name header (format `<company>-<application>`). — [Entur Getting started](https://developer.entur.no/docs/getting-started); [Journey Planner docs](https://developer.entur.no/docs/open-services/journey-planner)
- Rate limits: unidentified consumers 30 trip requests (60 other); identified with ET-Client-Name 500 (1,000 other). Endpoint: https://api.entur.io/journey-planner/v3/graphql. — [Entur rate limiting](https://beta.developer.entur.no/docs/open-services/journey-planner/rate-limiting)
- Partner services (for example ticketing) need a partnership agreement plus OAuth2. — [Entur partner services](https://developer.entur.no/docs/partner-services.md)
- CIQ: "Rekk" (free, powered by Entur, 5 nearest stops and departures with a pace suggestion, v0.1.4, about 10 downloads). "Mobi" (real-time departures; data provider unclear). Other-region CIQ apps: LiveBus, EM-Departures (Austria). Apple Watch "Færd" uses Entur data. Swedish open-source "Avgånär" (felwal/avganar) on GitHub is a CIQ departures app for Sweden. — [CIQ listing (search)](https://apps.garmin.com/en-US/apps/a0ab072b-9e58-4d96-b12f-d73947c59491); [App Store: Færd](https://apps.apple.com/bh/app/f%C3%A6rd/id1495539335); [GitHub avganar](https://www.github.com/felwal/avganar)

### Inferences
- A paid Norwegian transit CIQ app is feasible technically, but users expect transit info for free (the Entur app and Ruter app are free). Monetisation would be a small one-off price (estimate 20 to 50 NOK) or a "run/ski to the bus" pacing feature for runners and commuters. Low revenue ceiling.
- Selling tickets on the watch would require an Entur partner agreement plus Garmin Pay or NFC ticket support. Not investigated.

### Gaps
- Exact identity and download counts of the CIQ transit apps not verified (apps.garmin.com fetch blocked).

## 7. Orienteering, snowmobile routes, DNT/UT.no, mountain tools

### Takeaway
Orienteering is a small but Garmin-heavy niche. NOF had about 24,000 members in 2007 (old figure). Livelox (Norwegian) already monetises via federation licences and imports Garmin routes. Snowmobile trails are open NLOD data from Miljødirektoratet. UT.no/Nasjonal Turbase historically had an open API (CC BY-SA), but its current status was not confirmed.

### Cited Findings
- Norges Orienteringsforbund: about 400 clubs and just over 24,000 members (Dec 2007, outdated). — [Wikipedia: Norwegian Orienteering Federation](https://en.wikipedia.org/wiki/Norwegian_Orienteering_Federation)
- Livelox is built by Norwegian company Livelox AS. "Livelox Unlimited" is sold to national federations, with the annual fee based on active orienteers and routes uploaded. Livelox can import routes from Garmin Connect, Strava, Polar etc. — [Livelox About](https://www.livelox.com/Home/About); [Livelox national federations](https://livelox.com/Documentation/NationalFederations); [HOC Livelox guide](https://hoc.us.orienteering.org/wp-content/uploads/2024/09/LiveloxUserVer1.0.pdfHOC.pdf)
- NIF key figures reports (with membership per federation) exist for 2017 to 2024, but I did not extract the NOF figure. — [NIF nøkkeltallsrapport 2024](https://www.idrettsforbundet.no/contentassets/9f94ba79767846d9a67d1a56f4054dc2/nokkeltallsrapport-2024---norges-idrettsforbund.pdf)
- Snowmobile trails (snøscooterløyper): national dataset from Miljødirektoratet. Municipalities set the trails. Includes status and allowed periods. Licence NLOD, via REST API (kart.miljodirektoratet.no), WMS and Geonorge download. Some older Troms/Finnmark trails may be outdated. — [Geonorge product sheet 2025](https://dokument.geonorge.no/produktark/snøscooterløyper/5.2.2025/snøscooterløyper.pdf); [data.norge.no snøscooterløyper](https://data.norge.no/en/datasets/05c97024-7704-4d27-8920-13a79feb282e/snoscooterloyper)
- UT.no is a DNT service with content from clubs, municipalities and others. Nasjonal Turbase is the underlying platform. A Dec 2015 DNT presentation described a free REST API (GeoJSON, WGS84), CC BY-SA licence and no authentication. Current status unknown. — [UT.no om](https://ut.no/om-ut); [Speakerdeck: Åpen tur- og friluftsdata (2015)](https://speakerdeck.com/starefossen/apen-tur-og-friluftsdata)
- SSB table on Norsk Friluftsliv local branches and membership exists (not read). An SSB article says "eight of ten go in forest and mountains". — [SSB tabell 2](https://www.ssb.no/kultur-og-fritid/kultur/kulturstatistikk/idrett-og-friluftsliv/tabeller/tabell-2-norsk-friluftsliv.lokallag-og-medlemskap); [SSB: Åtte av ti går i skog og fjell](https://www.ssb.no/kultur-og-fritid/artikler-og-publikasjoner/atte-av-ti-gar-i-skog-og-fjell)

### Inferences
- Orienteering: Livelox already holds the federation-paid analysis role. A Garmin opportunity is narrower, for example a CIQ app for training courses with control punching by GPS (MapRun-style, not verified) for Nordic clubs, sold per club or per event.
- Snowmobile: an open NLOD dataset plus a seasonal, regulated activity concentrated in Finnmark/Troms/Nordland. A "legal trail plus status plus open period" offline map for Garmin GPS/watches could be a small, cheap paid map product (an estimate; Norwegian snowmobile owner numbers not found).
- DNT cabins: a "nearest DNT cabin, type (staffed/self-service/no service) and distance" CIQ glance plus route maps would be useful if the Nasjonal Turbase API is still open. Licence (CC BY-SA) would force share-alike on derived data, which complicates proprietary map products.

### Gaps
- Current NOF membership and Swedish/Finnish orienteering numbers; MapRun details; Garmin share among orienteers. None found.
- Current UT.no/Nasjonal Turbase API status (2025–26). Not found.
- Number of registered snowmobiles in Norway. Not searched.
- DNT membership numbers (about 300,000+ widely cited; not verified in this session).

## 8. Market size: Norwegian outdoor market and Garmin users

### Takeaway
No direct count of Garmin users in Norway was found. Proxies: the Norwegian Garmin sales entity reportedly has about 489 MNOK revenue (aggregator, unverified). Norwegians bought an estimated 840,000 smartwatches in 2023 (all brands). Garmin group revenue was a record in 2025, about $7.1bn, with about $7.9bn guided for 2026.

### Cited Findings
- Aggregator lists "Garmin Nordic Norway AS" (org.nr. 987199423) with revenue about 488.6 MNOK and 30 employees (year not stated; unverified). — [funnelfeedr](https://funnelfeedr.com/en/company/no/garmin-nordic-norway-as-987199423)
- Garmin acquired Norwegian distributor Belanor AS, renamed Garmin Norge AS. — [TWICE](https://www.twice.com/?p=56873)
- Garmin Q4 2025 revenue $2.125bn (+16.6%). Record consolidated revenue and record in all five segments in 2025. 2026 guidance about $7.9bn. — [Affärsvärlden](https://www.affarsvarlden.se/artikel/garmins-vd-rekordhoga-intakter)
- 2025 guidance about $7.1bn. — [road.cc](https://road.cc/content/news/garmin-celebrates-record-revenue-316605)
- Elektronikkbransjen consumer survey: 15% of Norwegian adults bought a smartwatch in 2022 (24% among 18–28-year-olds). The 2024 survey estimates 840,000 smartwatch units sold in 2023 (all brands). — [Forbrukerundersøkelsen 2023](https://www.elektronikkbransjen.no/files/2023/02/16/Forbrukerundersøkelsen%20januar%202023_presse.pdf); [Forbrukerundersøkelsen 2024](https://www.elektronikkbransjen.no/files/2024/02/15/FORBRUKERUNDERSØKELSEN_Presse%20Januar%202024.docx)

### Inferences
- Rough estimate only: if Garmin Norway's revenue is about 0.5 BNOK and the average Garmin wearable or outdoor device costs about 4,000 to 6,000 NOK, that implies on the order of 80,000 to 120,000 Garmin devices sold per year in Norway. With a 3–5 year device life, the installed base might be roughly 300,000 to 500,000 active Garmin users. This is a highly uncertain back-of-envelope estimate; revenue also includes marine, auto and aviation.
- Norway's high outdoor participation (8 in 10 go in forest and mountains; 42% fish; 558k registered hunters) combined with high income suggests above-average Garmin density per capita. No survey confirms Garmin share.

### Gaps
- No verified Garmin Norge AS / Garmin Nordic Norway AS annual accounts (Proff/Brreg not fetched). Revenue year and entity mapping unclear.
- No Norwegian sports-watch brand-share survey found. No Norsk Friluftsliv market-size figure (NOK) found.
- Connect IQ Store pages could not be fetched (apps.garmin.com is blocked in this session). Competitor prices, ratings and downloads need manual verification.
