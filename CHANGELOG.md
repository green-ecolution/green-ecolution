# Changelog

All notable changes to Green Ecolution will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> **Note on Versioning:** This project was reset to v0.1.0 starting from the consolidated
> monorepo structure. Previous versions (v1.0.0 - v1.2.1) are preserved as legacy releases
> from the early development phase before the backend and frontend were merged into a
> single repository. For legacy releases, see the
> [GitHub Releases](https://github.com/green-ecolution/green-ecolution/releases) page.

## [0.10.0](https://github.com/green-ecolution/green-ecolution/compare/v0.9.0...v0.10.0) (2026-12-21)


### ⚠ BREAKING CHANGES

* **modules:** the module key as namespace (GECO-46) ([#1195](https://github.com/green-ecolution/green-ecolution/issues/1195))
* **irrigation:** /api/v1/clusters/{cluster_id}/comments[/{comment_id}] is removed. Use /api/v1/targets/irrigation/cluster/{cluster_id}/comments. While irrigation is off the generic route answers 403 module.disabled instead of 404.
* **core:** ModuleManifest has a new `abilities` field; the core sensor catalog no longer labels soil_moisture and soil_tension.
* **core:** let modules declare their capacity kinds (GECO-29) ([#1163](https://github.com/green-ecolution/green-ecolution/issues/1163))
* **core:** name the core's fields and texts without a module (GECO-31) ([#1162](https://github.com/green-ecolution/green-ecolution/issues/1162))
* add people from the members page and show empty states in the settings ([#1155](https://github.com/green-ecolution/green-ecolution/issues/1155))
* **modules:** release modules per tenant (GECO-22) ([#1147](https://github.com/green-ecolution/green-ecolution/issues/1147))
* **settings:** simplify the task areas and drop the settings lock ([#1146](https://github.com/green-ecolution/green-ecolution/issues/1146))

### Features

* add people from the members page and show empty states in the settings ([#1155](https://github.com/green-ecolution/green-ecolution/issues/1155)) ([81302ac](https://github.com/green-ecolution/green-ecolution/commit/81302ac71d5067a80c59bbe227ba218440db64a4))
* **api:** add driver API for the mobile app ([#1138](https://github.com/green-ecolution/green-ecolution/issues/1138)) ([cc3f677](https://github.com/green-ecolution/green-ecolution/commit/cc3f677cc8b8f8b7980206f8bb612e63afb2aff2))
* **bins:** waste bins as inventory, emptying as task area (GECO-44) ([#1191](https://github.com/green-ecolution/green-ecolution/issues/1191)) ([25b3291](https://github.com/green-ecolution/green-ecolution/commit/25b3291d266346c2bca6ec275c58bbc07df69951))
* **frontend:** compact tree, sensor and watering history cards on the cluster dashboard ([#1128](https://github.com/green-ecolution/green-ecolution/issues/1128)) ([ac2f15e](https://github.com/green-ecolution/green-ecolution/commit/ac2f15ee154d78d3ed7e4bbb4608f85a11805b3f))
* **frontend:** dashboard overview, consistent list pages and accessible status colors ([#1137](https://github.com/green-ecolution/green-ecolution/issues/1137)) ([9009d78](https://github.com/green-ecolution/green-ecolution/commit/9009d78441395d574e0b6d4eb86dd6b7b962ee7b))
* **frontend:** settings by organization (GECO-20) ([#1145](https://github.com/green-ecolution/green-ecolution/issues/1145)) ([6032c16](https://github.com/green-ecolution/green-ecolution/commit/6032c16148ec9f8ba92d925b8acd7f02ad9870bd))
* **irrigation:** group and last watering in the tree list (GECO-45) ([#1194](https://github.com/green-ecolution/green-ecolution/issues/1194)) ([dc7a5ac](https://github.com/green-ecolution/green-ecolution/commit/dc7a5acbac4c2c3601d7c63369bcfdd794188a48))
* **module-kit:** object contributions in the frontend (GECO-43) ([#1190](https://github.com/green-ecolution/green-ecolution/issues/1190)) ([5636b7a](https://github.com/green-ecolution/green-ecolution/commit/5636b7aee8dd1d9143896eb35c02ceebd46aa282))
* **module-kit:** sorts, filter controls, map layers and companions for contributions (GECO-45) ([#1192](https://github.com/green-ecolution/green-ecolution/issues/1192)) ([759d956](https://github.com/green-ecolution/green-ecolution/commit/759d956aac00f2cfa60bc2676e382f366ea0e3bb))
* **modules:** object contributions between inventory and task modules (GECO-43) ([#1189](https://github.com/green-ecolution/green-ecolution/issues/1189)) ([7c980cf](https://github.com/green-ecolution/green-ecolution/commit/7c980cfc93cb7b855afd2643abd0a528476e3282))
* **modules:** release modules per tenant (GECO-22) ([#1147](https://github.com/green-ecolution/green-ecolution/issues/1147)) ([3768735](https://github.com/green-ecolution/green-ecolution/commit/376873537e0dc74f28264d1eba654c7926798ce7))
* **modules:** separate inventory and task modules (GECO-42) ([#1183](https://github.com/green-ecolution/green-ecolution/issues/1183)) ([10a3f3b](https://github.com/green-ecolution/green-ecolution/commit/10a3f3b28f2067fda274762ec5c648f7155e6c9a))
* new start page with module contributions (GECO-67) ([#1179](https://github.com/green-ecolution/green-ecolution/issues/1179)) ([62783e0](https://github.com/green-ecolution/green-ecolution/commit/62783e0f4dd3eb1adb26f0df676c7ba6e464cbd8))
* **settings:** simplify the task areas and drop the settings lock ([#1146](https://github.com/green-ecolution/green-ecolution/issues/1146)) ([678fa3b](https://github.com/green-ecolution/green-ecolution/commit/678fa3bd8ca2cdbe54f7c6fd58cf95e1ae7ea878))
* **trees:** trees as inventory, irrigation as task area (GECO-45) ([#1193](https://github.com/green-ecolution/green-ecolution/issues/1193)) ([86251a4](https://github.com/green-ecolution/green-ecolution/commit/86251a46cb3b04fefdcc3aa8a8d3ad3ac9e18058))


### Bug Fixes

* **deps:** make cargo-deny pass again ([#1159](https://github.com/green-ecolution/green-ecolution/issues/1159)) ([16f802c](https://github.com/green-ecolution/green-ecolution/commit/16f802cae4319150c1777135c4d44ee5096d765e))
* **frontend:** remove Flensburg and TBZ wording from the interface ([#1136](https://github.com/green-ecolution/green-ecolution/issues/1136)) ([39cd8ce](https://github.com/green-ecolution/green-ecolution/commit/39cd8ce2d7d35a928f52aaeec2badfe24a3e75c5))


### Documentation

* **handbook:** capture the dashboard and the new settings figures ([#1156](https://github.com/green-ecolution/green-ecolution/issues/1156)) ([97de18f](https://github.com/green-ecolution/green-ecolution/commit/97de18fc70ce1401347b254ec9412a91703db6f4))
* **README:** remove community vote section ([4804672](https://github.com/green-ecolution/green-ecolution/commit/48046721d6e49be60636a7dd7b97dc7e5cc7aec3))


### Code Refactoring

* **core:** let modules declare their capacity kinds (GECO-29) ([#1163](https://github.com/green-ecolution/green-ecolution/issues/1163)) ([bab43f4](https://github.com/green-ecolution/green-ecolution/commit/bab43f444764362e266db88067ed099c3d2fd15f))
* **core:** let modules declare their sensor abilities and parsers (GECO-30) ([#1164](https://github.com/green-ecolution/green-ecolution/issues/1164)) ([51e1d7c](https://github.com/green-ecolution/green-ecolution/commit/51e1d7c182ef442b16878d41af01fa96ccaa9004))
* **core:** name the core's fields and texts without a module (GECO-31) ([#1162](https://github.com/green-ecolution/green-ecolution/issues/1162)) ([28071cb](https://github.com/green-ecolution/green-ecolution/commit/28071cb43ee0bf71aec245a23e7f0e1eac20fb3e))
* **irrigation:** align the irrigation special paths (GECO-33) ([#1173](https://github.com/green-ecolution/green-ecolution/issues/1173)) ([14a0e7a](https://github.com/green-ecolution/green-ecolution/commit/14a0e7a3da5a81ec1b9b35b96d44b69dd0845f71))
* **modules:** the module key as namespace (GECO-46) ([#1195](https://github.com/green-ecolution/green-ecolution/issues/1195)) ([9cce502](https://github.com/green-ecolution/green-ecolution/commit/9cce502e002b9f2582a2e6686aa28f2771b1b4b4))

## [0.9.0](https://github.com/green-ecolution/green-ecolution/compare/v0.8.0...v0.9.0) (2026-10-29)


### ⚠ BREAKING CHANGES

* /api/v1/info/statistics returns sensorCount, vehicleCount, planCount and a modules list instead of treeCount, treeClusterCount and wateringPlanCount.
* generalize the core for domain modules ([#1106](https://github.com/green-ecolution/green-ecolution/issues/1106))

### Features

* add an organization scope switcher to the user menu ([#1116](https://github.com/green-ecolution/green-ecolution/issues/1116)) ([62a6497](https://github.com/green-ecolution/green-ecolution/commit/62a64976008eaa15995b61e5aa775de3f8c1151a))
* add the waste module with fill levels and collection tours ([#1114](https://github.com/green-ecolution/green-ecolution/issues/1114)) ([5a17fe9](https://github.com/green-ecolution/green-ecolution/commit/5a17fe9b29cc84989b26ae0ec493988b32029ce7))
* admin view with tenant overview for members of the root organization ([#1121](https://github.com/green-ecolution/green-ecolution/issues/1121)) ([705829e](https://github.com/green-ecolution/green-ecolution/commit/705829e0c5e7d6fd16861526da8d2efa2d1e7de7))
* **backend:** add module scaffold with per-organization activation ([#1105](https://github.com/green-ecolution/green-ecolution/issues/1105)) ([4389a8f](https://github.com/green-ecolution/green-ecolution/commit/4389a8f5886ca7e0668b96fb4fea25ff67390003))
* **backend:** persist the route itinerary and export it as GPX waypoints ([#1122](https://github.com/green-ecolution/green-ecolution/issues/1122)) ([808b471](https://github.com/green-ecolution/green-ecolution/commit/808b47133bc9a6457b20d8f5347812ccc551976f))
* **devcli:** add geco developer console for the local stack ([#1101](https://github.com/green-ecolution/green-ecolution/issues/1101)) ([2ac3efc](https://github.com/green-ecolution/green-ecolution/commit/2ac3efc8eca4b12fb40ab2f4c357a99578056c11))
* **frontend:** move irrigation into a module package with per-organization switches ([#1111](https://github.com/green-ecolution/green-ecolution/issues/1111)) ([c2fa899](https://github.com/green-ecolution/green-ecolution/commit/c2fa89994b84d8616dbe384e7de447fc62b2c180))
* **frontend:** move resources to another organization from their action menus ([#1118](https://github.com/green-ecolution/green-ecolution/issues/1118)) ([db6edda](https://github.com/green-ecolution/green-ecolution/commit/db6edda21f3dbbd61a6b2bafc1fe2669b054ed2e))
* generalize the core for domain modules ([#1106](https://github.com/green-ecolution/green-ecolution/issues/1106)) ([27d2d71](https://github.com/green-ecolution/green-ecolution/commit/27d2d710eed5c69e656b1e259cb534ac4563e95f))
* move irrigation into its own module crates ([#1107](https://github.com/green-ecolution/green-ecolution/issues/1107)) ([d395a32](https://github.com/green-ecolution/green-ecolution/commit/d395a32eb8f54e5bdedd2f70a5fc66a164318075))
* prepare the core for cargo-volume collection tours ([#1113](https://github.com/green-ecolution/green-ecolution/issues/1113)) ([41f3336](https://github.com/green-ecolution/green-ecolution/commit/41f3336e8f14b905a34e0c81fc26b9d16e864d0d))
* **watering-plan:** allow leaving out the vehicle's water tank when a trailer is attached ([#1104](https://github.com/green-ecolution/green-ecolution/issues/1104)) ([1294879](https://github.com/green-ecolution/green-ecolution/commit/1294879ed9cec8010f578fcb7ad9e73a71c55f96)), closes [#116](https://github.com/green-ecolution/green-ecolution/issues/116)


### Bug Fixes

* **backend:** harden module startup checks and migration handling ([#1112](https://github.com/green-ecolution/green-ecolution/issues/1112)) ([db3c9f4](https://github.com/green-ecolution/green-ecolution/commit/db3c9f454f86b8b1dfcfaf5281c5ba32ee14a7b1))
* **frontend:** filter plan form vehicles by transporter and trailer type ([#1120](https://github.com/green-ecolution/green-ecolution/issues/1120)) ([d8e309d](https://github.com/green-ecolution/green-ecolution/commit/d8e309d7cc49f60259ca718cbee63e4f853aaf93))
* make module switches set by a parent organization binding for its sub-units ([#1115](https://github.com/green-ecolution/green-ecolution/issues/1115)) ([586462b](https://github.com/green-ecolution/green-ecolution/commit/586462b35cf8c8a8379b1b185e5c1299584476f4))
* scope start points, fill filters and plugin ingest to the right organization ([#1117](https://github.com/green-ecolution/green-ecolution/issues/1117)) ([3f703dc](https://github.com/green-ecolution/green-ecolution/commit/3f703dc3df8b2a6acd9ea8d1c3defe433e523e33))


### Documentation

* **handbook:** replace the remaining placeholder figures and seed waste demo data ([#1119](https://github.com/green-ecolution/green-ecolution/issues/1119)) ([f7072d8](https://github.com/green-ecolution/green-ecolution/commit/f7072d88e4d73cdc7a7be894a76efa3379ca96b3))

## [0.8.0](https://github.com/green-ecolution/green-ecolution/compare/v0.7.0...v0.8.0) (2026-10-09)


### Features

* **frontend:** give the map more room on mobile ([#1090](https://github.com/green-ecolution/green-ecolution/issues/1090)) ([efe2a4b](https://github.com/green-ecolution/green-ecolution/commit/efe2a4bb731d6628d2b4ddf0752c5c1853969016))
* **frontend:** show prepared sensors in a separate tab of the sensor list ([#1088](https://github.com/green-ecolution/green-ecolution/issues/1088)) ([2249172](https://github.com/green-ecolution/green-ecolution/commit/224917269853620c7019bbdafbf7b714fa36fe0c))
* **plugin:** grant device access to plugin views and issue single-use view tickets ([#1086](https://github.com/green-ecolution/green-ecolution/issues/1086)) ([2bf0b80](https://github.com/green-ecolution/green-ecolution/commit/2bf0b80724d957bf6103a4d8e91f877fb2af535a))
* **plugin:** serve in-cluster plugin views through a backend reverse proxy ([#1091](https://github.com/green-ecolution/green-ecolution/issues/1091)) ([c8b027d](https://github.com/green-ecolution/green-ecolution/commit/c8b027d1b80b1d4f707a64fbf6bebb0d8ad1030d))
* **sensor:** collapse data quality issue list to the newest five ([#1084](https://github.com/green-ecolution/green-ecolution/issues/1084)) ([5a610bd](https://github.com/green-ecolution/green-ecolution/commit/5a610bd8e30ccfefd02e3d5df1e00d0d1f6a6b5b))
* **sensor:** redesign sensor detail dashboard ([#1085](https://github.com/green-ecolution/green-ecolution/issues/1085)) ([99fa873](https://github.com/green-ecolution/green-ecolution/commit/99fa873d4b3cfb5b047c16a249149f47dbecb22c))


### Bug Fixes

* **frontend:** keep mobile nav above the map drawer ([#1087](https://github.com/green-ecolution/green-ecolution/issues/1087)) ([fd915a8](https://github.com/green-ecolution/green-ecolution/commit/fd915a86aa3b956f7e5d97681c058ddf2b62f548))
* **frontend:** make the language switcher reachable and stop it stretching ([#1059](https://github.com/green-ecolution/green-ecolution/issues/1059)) ([d0d84ab](https://github.com/green-ecolution/green-ecolution/commit/d0d84ab9520eb7390863524b3a75af3ae021045d))
* **frontend:** read soil temperature from generic sensor readings in map panel ([#1089](https://github.com/green-ecolution/green-ecolution/issues/1089)) ([346998d](https://github.com/green-ecolution/green-ecolution/commit/346998d8b860d6c5648ba126bac834db09927033))
* **watering-plan:** drop the 'Kein Fahrzeug' option from the vehicle select ([#1057](https://github.com/green-ecolution/green-ecolution/issues/1057)) ([c024984](https://github.com/green-ecolution/green-ecolution/commit/c024984747102dc85a9605c7e303d553a4d0a47e)), closes [#60](https://github.com/green-ecolution/green-ecolution/issues/60)


### Performance Improvements

* **backend:** speed up large-data read paths and store cluster boundaries ([#1066](https://github.com/green-ecolution/green-ecolution/issues/1066)) ([7a77816](https://github.com/green-ecolution/green-ecolution/commit/7a778169edead57699c4a009c2045c2952b6458a))

## [0.7.0](https://github.com/green-ecolution/green-ecolution/compare/v0.6.0...v0.7.0) (2026-09-20)


### Features

* accept planned plantings and surface form validation errors ([#1024](https://github.com/green-ecolution/green-ecolution/issues/1024)) ([79938f2](https://github.com/green-ecolution/green-ecolution/commit/79938f2e1446ad272e5f865e6fb0fa1817994398))
* **bench:** add criterion and benchdb scaling benchmarks ([#1054](https://github.com/green-ecolution/green-ecolution/issues/1054)) ([7c5f970](https://github.com/green-ecolution/green-ecolution/commit/7c5f970e6495a29204bb9fa78e589dfcd6ff0776))
* **frontend:** drag an active watering plan back to planned ([#1023](https://github.com/green-ecolution/green-ecolution/issues/1023)) ([0513bf0](https://github.com/green-ecolution/green-ecolution/commit/0513bf023b7c7ba3417a4f1c13f11f2a13ba3a7c))
* **handbook:** add the user handbook as in-app help and PDF ([#1018](https://github.com/green-ecolution/green-ecolution/issues/1018)) ([24db439](https://github.com/green-ecolution/green-ecolution/commit/24db43984f1a57051fbb493d0aa63b1547e33e7b))
* **lists:** server-side search, filters and sorting for all entity lists ([#1055](https://github.com/green-ecolution/green-ecolution/issues/1055)) ([7a43739](https://github.com/green-ecolution/green-ecolution/commit/7a43739065c7cd5c28cfaa7278908230f5d2a9bc))
* **plugin:** add plugin system with api-key ingest and embedded views ([#1034](https://github.com/green-ecolution/green-ecolution/issues/1034)) ([7c96fb6](https://github.com/green-ecolution/green-ecolution/commit/7c96fb6a914ef66aeb224a7ff86a0b2e7060ea81))
* **settings:** add per-organization settings with inheritance and history ([#1035](https://github.com/green-ecolution/green-ecolution/issues/1035)) ([4bff1e4](https://github.com/green-ecolution/green-ecolution/commit/4bff1e40dfabbc961922b87b0bd0ca81a91e8bf3))
* **settings:** manage operational defaults per organization ([#1051](https://github.com/green-ecolution/green-ecolution/issues/1051)) ([4aecf1c](https://github.com/green-ecolution/green-ecolution/commit/4aecf1c0d74264d9dd1977918e7416916f116362))
* **settings:** set the map viewport per organization ([#1052](https://github.com/green-ecolution/green-ecolution/issues/1052)) ([14bc171](https://github.com/green-ecolution/green-ecolution/commit/14bc171b3a5efa1c41c489d9dd13b3f68a28d4b2))
* **trees:** redesign the tree list with server-side search, filters and sorting ([#1053](https://github.com/green-ecolution/green-ecolution/issues/1053)) ([29dc520](https://github.com/green-ecolution/green-ecolution/commit/29dc520a5b8d80839a54147719c71897e25e4f1a))


### Bug Fixes

* derive the vehicle status from its watering plan ([#1020](https://github.com/green-ecolution/green-ecolution/issues/1020)) ([707cdf6](https://github.com/green-ecolution/green-ecolution/commit/707cdf68aa428d267b853914a48007a4e9b8c54d))
* **frontend:** exclude the handbook PDF from the PWA navigation fallback ([#1032](https://github.com/green-ecolution/green-ecolution/issues/1032)) ([769273f](https://github.com/green-ecolution/green-ecolution/commit/769273f002a4dfee3aacc249afe906ddd887065f))
* **frontend:** keep the error page cable above the text ([#1016](https://github.com/green-ecolution/green-ecolution/issues/1016)) ([114eb7c](https://github.com/green-ecolution/green-ecolution/commit/114eb7c7bf7b7ae301afd8280f38eab803c4d845))
* **map:** keep the map panel content inside the panel ([#1031](https://github.com/green-ecolution/green-ecolution/issues/1031)) ([af2b842](https://github.com/green-ecolution/green-ecolution/commit/af2b842f574b13dba6e831dc8b412fe6713602b3))


### Documentation

* **handbook:** document how to navigate the map ([2121328](https://github.com/green-ecolution/green-ecolution/commit/2121328dc976fbabb1b4b209fedac3b50697b067))
* **handbook:** mention the in-app help button in the intro chapter ([33df976](https://github.com/green-ecolution/green-ecolution/commit/33df976679ab1569d3e504d12c36ea24cd2bf6ae))
* **handbook:** re-shoot the plugin install figure ([1a8cbf5](https://github.com/green-ecolution/green-ecolution/commit/1a8cbf5cbb182e2bc6f3d83d54f8d7cbee1afa9f))

## [0.6.0](https://github.com/green-ecolution/green-ecolution/compare/v0.5.1...v0.6.0) (2026-09-03)


### Features

* add comments to tree clusters and watering plans ([#1013](https://github.com/green-ecolution/green-ecolution/issues/1013)) ([b6027a1](https://github.com/green-ecolution/green-ecolution/commit/b6027a1890512b7e91e5f412eff76ef63e5373ac))
* **api:** make the error contract translatable ([#999](https://github.com/green-ecolution/green-ecolution/issues/999)) ([bdc1b87](https://github.com/green-ecolution/green-ecolution/commit/bdc1b871a56858099874a43bb12df7554b63748b))
* **backend:** harden the API surface and refuse insecure configurations (OP[#1110](https://github.com/green-ecolution/green-ecolution/issues/1110)) ([#1011](https://github.com/green-ecolution/green-ecolution/issues/1011)) ([090e0e2](https://github.com/green-ecolution/green-ecolution/commit/090e0e2bd6202cd4e677ef13094ccc7958230725))
* count page views on the demo instance ([#1015](https://github.com/green-ecolution/green-ecolution/issues/1015)) ([f845235](https://github.com/green-ecolution/green-ecolution/commit/f845235014119efeab9e5dbe0c697eaa37b4d3bd))
* **frontend:** make the interface translatable and add English ([#1012](https://github.com/green-ecolution/green-ecolution/issues/1012)) ([f86a8c9](https://github.com/green-ecolution/green-ecolution/commit/f86a8c9508de24cc8de2d3d91c478da4951e8d19))
* **keycloak-theme:** add the Green Ecolution login theme ([#996](https://github.com/green-ecolution/green-ecolution/issues/996)) ([52c6ffe](https://github.com/green-ecolution/green-ecolution/commit/52c6ffe0716b550431da48b9ef31e08f666ab788))
* **sensor:** flag implausible readings and surface data quality ([#998](https://github.com/green-ecolution/green-ecolution/issues/998)) ([17e75a4](https://github.com/green-ecolution/green-ecolution/commit/17e75a45c661da58d9d90df9455842118a5f54dc))


### Bug Fixes

* **backend:** close the second self-lockout path through role definitions (OP[#3133](https://github.com/green-ecolution/green-ecolution/issues/3133)) ([#991](https://github.com/green-ecolution/green-ecolution/issues/991)) ([6be1193](https://github.com/green-ecolution/green-ecolution/commit/6be119359d58a3f87ed895a13b73ddae752a83b8))
* **backend:** give the login-free demo user an organization ([#1014](https://github.com/green-ecolution/green-ecolution/issues/1014)) ([9a9f88b](https://github.com/green-ecolution/green-ecolution/commit/9a9f88b7c24090a91490bcc17d6409d2c7b8a624))
* **backend:** release the contact person on an organization change (OP[#3101](https://github.com/green-ecolution/green-ecolution/issues/3101)) ([#990](https://github.com/green-ecolution/green-ecolution/issues/990)) ([5e5ddc2](https://github.com/green-ecolution/green-ecolution/commit/5e5ddc245ac1a772465b11c43726555d6d4ca07b))
* **breadcrumb:** render separator as sibling li (OP[#1299](https://github.com/green-ecolution/green-ecolution/issues/1299)) ([#988](https://github.com/green-ecolution/green-ecolution/issues/988)) ([c9899dd](https://github.com/green-ecolution/green-ecolution/commit/c9899dd7d81d6adcc6318dc07700a31a5b7f1c52))
* **frontend:** measure the two-pane container when it mounts late ([#1000](https://github.com/green-ecolution/green-ecolution/issues/1000)) ([9b96d6e](https://github.com/green-ecolution/green-ecolution/commit/9b96d6e52dc492321d0e620c1a45910bc4e538c7))
* **frontend:** offer only valid status transitions in the watering plan status dialog (OP[#1298](https://github.com/green-ecolution/green-ecolution/issues/1298)) ([#986](https://github.com/green-ecolution/green-ecolution/issues/986)) ([7f0711a](https://github.com/green-ecolution/green-ecolution/commit/7f0711adf0feb77b24293295e7d6ef37478fd859))
* **frontend:** only start the auth redirect on a click, not on hover (OP[#1124](https://github.com/green-ecolution/green-ecolution/issues/1124)) ([#992](https://github.com/green-ecolution/green-ecolution/issues/992)) ([a2f189b](https://github.com/green-ecolution/green-ecolution/commit/a2f189b80ea821ba75192824668679b179f20870))
* **frontend:** only warn about unsaved changes when a form was actually edited (OP[#1300](https://github.com/green-ecolution/green-ecolution/issues/1300)) ([#989](https://github.com/green-ecolution/green-ecolution/issues/989)) ([35e5aed](https://github.com/green-ecolution/green-ecolution/commit/35e5aedb9c519238500c6a1122d2d362033a863f))
* **frontend:** recover from an aborted Keycloak handover (OP[#3476](https://github.com/green-ecolution/green-ecolution/issues/3476)) ([#1001](https://github.com/green-ecolution/green-ecolution/issues/1001)) ([4f0edd1](https://github.com/green-ecolution/green-ecolution/commit/4f0edd10af244a0972da0d1dbddff8366a9d665a))
* invalidate the watering status when no calibration applies ([#995](https://github.com/green-ecolution/green-ecolution/issues/995)) ([15dd275](https://github.com/green-ecolution/green-ecolution/commit/15dd2757cbe0176192fcec29cf3bd269b78f147a))

## [0.5.1](https://github.com/green-ecolution/green-ecolution/compare/v0.5.0...v0.5.1) (2026-08-22)


### Features

* choose the organization when creating a watering group (OP[#3203](https://github.com/green-ecolution/green-ecolution/issues/3203)) ([#976](https://github.com/green-ecolution/green-ecolution/issues/976)) ([4cfbe26](https://github.com/green-ecolution/green-ecolution/commit/4cfbe260a1cb46eda097bc7be896c593293309db))
* mark employees as selectable for watering plan assignment (OP[#3197](https://github.com/green-ecolution/green-ecolution/issues/3197)) ([#974](https://github.com/green-ecolution/green-ecolution/issues/974)) ([85ea717](https://github.com/green-ecolution/green-ecolution/commit/85ea71734cb203b403e2dda076b9f0a85f237add))
* **tiles:** export tree positions for the allowed-paths changeset ([#978](https://github.com/green-ecolution/green-ecolution/issues/978)) ([23bd2f2](https://github.com/green-ecolution/green-ecolution/commit/23bd2f26a28a1da19a8e116b8aadaae9a24c23db))


### Bug Fixes

* **backend:** set watering status to just watered after a finished plan (OP[#3144](https://github.com/green-ecolution/green-ecolution/issues/3144)) ([#968](https://github.com/green-ecolution/green-ecolution/issues/968)) ([03c3e84](https://github.com/green-ecolution/green-ecolution/commit/03c3e84ec4a62f2606e61b0e45e0ebb1eb58a2d0))
* **frontend:** invalidate neighbouring aggregates after mutations (OP[#3195](https://github.com/green-ecolution/green-ecolution/issues/3195)) ([#971](https://github.com/green-ecolution/green-ecolution/issues/971)) ([7163a48](https://github.com/green-ecolution/green-ecolution/commit/7163a48ce67b8465f19ab91b46144067c41b4ed0))
* **frontend:** show only assigned users on watering plan detail (OP[#3193](https://github.com/green-ecolution/green-ecolution/issues/3193)) ([#970](https://github.com/green-ecolution/green-ecolution/issues/970)) ([e865391](https://github.com/green-ecolution/green-ecolution/commit/e8653914a211d08390baa77e85d362be2fe970b1))
* **frontend:** show stored avatars in the member management ([#972](https://github.com/green-ecolution/green-ecolution/issues/972)) ([37d00a9](https://github.com/green-ecolution/green-ecolution/commit/37d00a942ccdc482a9c87482c9971f8a40859e2f))
* save vehicles again and surface API errors in the form (OP[#3198](https://github.com/green-ecolution/green-ecolution/issues/3198)) ([#973](https://github.com/green-ecolution/green-ecolution/issues/973)) ([ea18089](https://github.com/green-ecolution/green-ecolution/commit/ea18089d6639ff3d3dd7eb592a560ab07d36f32e))
* stop offering selection on the watering plan board without permission (OP[#3196](https://github.com/green-ecolution/green-ecolution/issues/3196)) ([#977](https://github.com/green-ecolution/green-ecolution/issues/977)) ([f9d58b3](https://github.com/green-ecolution/green-ecolution/commit/f9d58b358cd597a149a686fca7672e758713e559))
* surface the real cause of a rejected request instead of a duplicate-record message (OP[#3204](https://github.com/green-ecolution/green-ecolution/issues/3204)) ([#975](https://github.com/green-ecolution/green-ecolution/issues/975)) ([faa124a](https://github.com/green-ecolution/green-ecolution/commit/faa124aaffb821fa558e6d2bfbc79d6066f66d09))

## [0.5.0](https://github.com/green-ecolution/green-ecolution/compare/v0.4.0...v0.5.0) (2026-08-18)


### Features

* **backend:** add RBAC foundation with organization tree and db-backed roles ([#921](https://github.com/green-ecolution/green-ecolution/issues/921)) ([4534d10](https://github.com/green-ecolution/green-ecolution/commit/4534d104bd24dade2f248828eed54d7405e43801))
* **backend:** require organization membership for user profiles ([#938](https://github.com/green-ecolution/green-ecolution/issues/938)) ([7673cee](https://github.com/green-ecolution/green-ecolution/commit/7673cee5fb1ce75ca352157617c8ce078e0e9f82))
* **backend:** scope resources to organizations with transfer-based delegation and endpoint enforcement ([#923](https://github.com/green-ecolution/green-ecolution/issues/923)) ([30639af](https://github.com/green-ecolution/green-ecolution/commit/30639af64600549a4e49fac09da5eb4509a6a125))
* **dashboard:** replace raw soil-moisture chart with REW-based water supply view ([#918](https://github.com/green-ecolution/green-ecolution/issues/918)) ([30d6b61](https://github.com/green-ecolution/green-ecolution/commit/30d6b61ee6dab144f76e4a1bfd62b1a987847433))
* **frontend:** add KA5 soil texture triangle dialog for cluster soil condition ([#904](https://github.com/green-ecolution/green-ecolution/issues/904)) ([2cb4e8b](https://github.com/green-ecolution/green-ecolution/commit/2cb4e8b144e94e5151015c59a519320081ada30f))
* **frontend:** app-wide settings area with role management ([#939](https://github.com/green-ecolution/green-ecolution/issues/939)) ([9c7f115](https://github.com/green-ecolution/green-ecolution/commit/9c7f11584f81373ddea02312726a67955e210795))
* **frontend:** gate in-page actions by RBAC permission ([#937](https://github.com/green-ecolution/green-ecolution/issues/937)) ([827c10b](https://github.com/green-ecolution/green-ecolution/commit/827c10b50f5d2dd7d15a8c0d23c8dcce40a7c9e1))
* **frontend:** gate routes and nav entries by permission ([#925](https://github.com/green-ecolution/green-ecolution/issues/925)) ([54e1d15](https://github.com/green-ecolution/green-ecolution/commit/54e1d158267d46bdf3cef3505a0a9db3a57d11c8))
* manage members with roles, organization and profile (OP[#3121](https://github.com/green-ecolution/green-ecolution/issues/3121)) ([#966](https://github.com/green-ecolution/green-ecolution/issues/966)) ([b60e40c](https://github.com/green-ecolution/green-ecolution/commit/b60e40c1f3d222e74d75f00a100b9b3f518e8af3))
* manage organizations in the settings area (OP[#3113](https://github.com/green-ecolution/green-ecolution/issues/3113)) ([#956](https://github.com/green-ecolution/green-ecolution/issues/956)) ([afcfcd1](https://github.com/green-ecolution/green-ecolution/commit/afcfcd17797096d5b1e634a32c65243e72686774))
* **swagger:** enable OIDC login with access token forwarding ([#922](https://github.com/green-ecolution/green-ecolution/issues/922)) ([f7e4870](https://github.com/green-ecolution/green-ecolution/commit/f7e487001929eb14e12b0e3c5b1c5ca3bb335ff9))
* **treecluster:** rebuild detail page as monitoring dashboard with soil-moisture history ([#915](https://github.com/green-ecolution/green-ecolution/issues/915)) ([a81f949](https://github.com/green-ecolution/green-ecolution/commit/a81f94931554d6abdf0545a2aaea2621086bdf25))
* **user:** display avatar from user profile via new GET /users/me endpoint ([#917](https://github.com/green-ecolution/green-ecolution/issues/917)) ([a7bb4f9](https://github.com/green-ecolution/green-ecolution/commit/a7bb4f9b92f0abf17fbb3beed771ead39a1562b3))


### Bug Fixes

* **deps:** bump h2 to 0.4.16 (RUSTSEC-2026-0258) ([4d6756a](https://github.com/green-ecolution/green-ecolution/commit/4d6756ab548335bd164a617736d495b0a85576e1))
* **frontend:** dedupe OIDC callback to avoid invalid_code on double exchange ([4108e47](https://github.com/green-ecolution/green-ecolution/commit/4108e47a242ee0185d6a5416f45aa40c752f57e7))
* **frontend:** keep sidebar footer always visible ([#919](https://github.com/green-ecolution/green-ecolution/issues/919)) ([b7fa5b8](https://github.com/green-ecolution/green-ecolution/commit/b7fa5b8b0012fb0fb1786c13bc837056ed4db89b))
* **frontend:** restore overlay animations and rework motion foundations ([#957](https://github.com/green-ecolution/green-ecolution/issues/957)) ([818d77d](https://github.com/green-ecolution/green-ecolution/commit/818d77d169fc1404e58c85168e7bc909a6633553))

## [0.4.0](https://github.com/green-ecolution/green-ecolution/compare/v0.3.0...v0.4.0) (2026-07-15)


### Features

* **backend:** serve liveness and readiness probes under /api ([#876](https://github.com/green-ecolution/green-ecolution/issues/876)) ([5e2a8a9](https://github.com/green-ecolution/green-ecolution/commit/5e2a8a97b345df5e792d0c2ddb8dd4111b4ab083))
* **frontend:** add compass, 3D tilt and GPS map controls with watering status legend ([#889](https://github.com/green-ecolution/green-ecolution/issues/889)) ([5379229](https://github.com/green-ecolution/green-ecolution/commit/53792297d3871c8012d1f8efb9ed49d4ef1f98d6))
* **frontend:** add debug button to clear service worker and cache ([4cec8c0](https://github.com/green-ecolution/green-ecolution/commit/4cec8c0d4459d953176d131ef85a9ddc06d05e08))
* **frontend:** replace sidebar logout link with user profile dropdown ([#891](https://github.com/green-ecolution/green-ecolution/issues/891)) ([836a2e0](https://github.com/green-ecolution/green-ecolution/commit/836a2e0c783fb5fa95bb8afdba6956a44dcde800))
* **frontend:** show watering status instead of soil moisture in cluster map panel ([#870](https://github.com/green-ecolution/green-ecolution/issues/870)) ([ce08d13](https://github.com/green-ecolution/green-ecolution/commit/ce08d13ee627a77e5a717299337a2adeed128723))
* **frontend:** unify treecluster edit flow and move delete into dashboard split button ([#890](https://github.com/green-ecolution/green-ecolution/issues/890)) ([2bd2769](https://github.com/green-ecolution/green-ecolution/commit/2bd2769e4df24b0f9cfa21302443f5c963c48ad6))
* **layout:** add collapsible sidebar with persisted state ([#886](https://github.com/green-ecolution/green-ecolution/issues/886)) ([74a65c5](https://github.com/green-ecolution/green-ecolution/commit/74a65c5ea76c1f9d9c716e4f2cabeecd093ccc44))
* **routing:** persist start points as a database entity with CRUD API ([#887](https://github.com/green-ecolution/green-ecolution/issues/887)) ([930271a](https://github.com/green-ecolution/green-ecolution/commit/930271ab03aad59471092730defb85a5c3af2a1e))
* **routing:** reactivate watering plan route optimization via streamlet (GECO-127) ([#883](https://github.com/green-ecolution/green-ecolution/issues/883)) ([31b6c17](https://github.com/green-ecolution/green-ecolution/commit/31b6c172886c06b90f62e7fc76d50a88327850e7))
* **routing:** show start and refill point markers on watering plan maps ([#888](https://github.com/green-ecolution/green-ecolution/issues/888)) ([c863c19](https://github.com/green-ecolution/green-ecolution/commit/c863c19f14b6019665db3e3048dbb2496dffae44))
* **sensor:** paginate sensor readings endpoint with time filter ([#900](https://github.com/green-ecolution/green-ecolution/issues/900)) ([441f81b](https://github.com/green-ecolution/green-ecolution/commit/441f81bd70307d042d4c1f25b1718b99ee6e0700))
* **sensor:** show LoRaWAN send interval on "Letztes Signal" card (GECO-264) ([#862](https://github.com/green-ecolution/green-ecolution/issues/862)) ([55ee510](https://github.com/green-ecolution/green-ecolution/commit/55ee510b4246a57fff9b345db2cdd8943e6882b0))
* **watering-plans:** replace list view with drag-and-drop kanban board (GECO-190) ([#885](https://github.com/green-ecolution/green-ecolution/issues/885)) ([fe0ad58](https://github.com/green-ecolution/green-ecolution/commit/fe0ad580bc85030d9a00baec312c374e239dd73e))


### Bug Fixes

* **auth:** stabilize session handling in PWA and desktop ([#901](https://github.com/green-ecolution/green-ecolution/issues/901)) ([ce7b548](https://github.com/green-ecolution/green-ecolution/commit/ce7b548bf847767de407786a6c3fb78ffb063376))
* **backend:** harden MQTT ingest, vehicle roles, cluster events and API error responses ([#865](https://github.com/green-ecolution/green-ecolution/issues/865)) ([602a395](https://github.com/green-ecolution/green-ecolution/commit/602a39561af090c13a8d823591e2cfb455fe14d5))
* **backend:** watering-plan data integrity, list resilience and cluster search hardening ([#866](https://github.com/green-ecolution/green-ecolution/issues/866)) ([ce6e6ab](https://github.com/green-ecolution/green-ecolution/commit/ce6e6ab674f78ebf33c506abf63eaa707c90b9f9))
* **frontend:** center watering plan board columns on wide screens (GECO-190) ([fe84316](https://github.com/green-ecolution/green-ecolution/commit/fe84316d6d7fd11666954546688e1b94a0e906b8))
* **frontend:** pin lottie-react to its ESM build under vite 8 ([a02e13a](https://github.com/green-ecolution/green-ecolution/commit/a02e13af1ddadafc29678276a9744eaa29e0ebd9))
* **frontend:** require start point and preselect default depot in watering plans ([#892](https://github.com/green-ecolution/green-ecolution/issues/892)) ([5896240](https://github.com/green-ecolution/green-ecolution/commit/58962406e8a33fe29dfb1a2f355314c4efb94f6d))
* **migrate:** make reset managed-DB compatible and support optional schema ([#867](https://github.com/green-ecolution/green-ecolution/issues/867)) ([f9ac38c](https://github.com/green-ecolution/green-ecolution/commit/f9ac38ce04d97ae5967dffade65b93031a8f00af))

## [0.3.0](https://github.com/green-ecolution/green-ecolution/compare/v0.2.1...v0.3.0) (2026-07-01)


### Features

* **health:** add readiness endpoint with dependency check (GECO-231) ([#849](https://github.com/green-ecolution/green-ecolution/issues/849)) ([5617a4f](https://github.com/green-ecolution/green-ecolution/commit/5617a4f224da5c8d4606260fa593eca9285d1927))
* **import:** add import-kataster-fl CLI to upsert Flensburg cadastre trees ([#829](https://github.com/green-ecolution/green-ecolution/issues/829)) ([11b8266](https://github.com/green-ecolution/green-ecolution/commit/11b82665863499e6f3dad96dde8f101d1181a79a))
* **logging:** flatten JSON log output for Loki ingestion (GECO-230) ([#847](https://github.com/green-ecolution/green-ecolution/issues/847)) ([4a55e4a](https://github.com/green-ecolution/green-ecolution/commit/4a55e4ac4ff1ef64ebb8e015a1ddf450d637c7b2))
* **logging:** lift request_id to a top-level log field (GECO-227) ([#848](https://github.com/green-ecolution/green-ecolution/issues/848)) ([f670756](https://github.com/green-ecolution/green-ecolution/commit/f67075691a0bcc7582b689fec7e3ef71b2db675f))
* **map:** cluster detail side panel with docked layout and mobile drawer (GECO-196) ([#827](https://github.com/green-ecolution/green-ecolution/issues/827)) ([5fdf2a8](https://github.com/green-ecolution/green-ecolution/commit/5fdf2a8c5f421692eeb6def9733d41ee2452e2ef))
* **map:** rebuild the interactive map on MapLibre GL (GECO-250) ([#851](https://github.com/green-ecolution/green-ecolution/issues/851)) ([fc96b2f](https://github.com/green-ecolution/green-ecolution/commit/fc96b2f3428b10289acad73f7bc3736da50ae60b))
* **map:** show watering-group boundary around clustered trees (GECO-150) ([#820](https://github.com/green-ecolution/green-ecolution/issues/820)) ([b02c24f](https://github.com/green-ecolution/green-ecolution/commit/b02c24f72019a74e16e07a3804fb41745eb47942))
* **nav:** redesign sidebar as always-expanded rail ([#826](https://github.com/green-ecolution/green-ecolution/issues/826)) ([a97a606](https://github.com/green-ecolution/green-ecolution/commit/a97a6069fa1e154312e5d615098da2857d305d1b))
* **sensor:** activate and relink sensors to trees from the detail page without QR (GECO-258) ([#853](https://github.com/green-ecolution/green-ecolution/issues/853)) ([84093d5](https://github.com/green-ecolution/green-ecolution/commit/84093d5343247e373095521968ef0e5ce573803b))
* **sensor:** capture and visualize LoRaWAN signal strength (GECO-218) ([#861](https://github.com/green-ecolution/green-ecolution/issues/861)) ([244affa](https://github.com/green-ecolution/green-ecolution/commit/244affa6acffadef271932539b28dfbf14012dd3))
* **treecluster:** card-grid overview with search, filters, sorting & status statistics (GECO-212) ([#837](https://github.com/green-ecolution/green-ecolution/issues/837)) ([4ec0d87](https://github.com/green-ecolution/green-ecolution/commit/4ec0d872ed464ef110955a23e38a0c5e05c6e413))
* **watering:** soil-type and age-aware status for volumetric soil-moisture sensors (GECO-151) ([#828](https://github.com/green-ecolution/green-ecolution/issues/828)) ([fea763f](https://github.com/green-ecolution/green-ecolution/commit/fea763fd88a8f756ca1f8dfbce2ba8f840c77ff7))


### Bug Fixes

* **cluster:** persist geometry column on tree cluster save (GECO-248) ([#850](https://github.com/green-ecolution/green-ecolution/issues/850)) ([9dfbbef](https://github.com/green-ecolution/green-ecolution/commit/9dfbbef01b3bc08b961eb84473a002b894ecc379))
* correct release notes URL ([#836](https://github.com/green-ecolution/green-ecolution/issues/836)) ([4d33374](https://github.com/green-ecolution/green-ecolution/commit/4d33374b886b1cf3817e7eb88512dfa69e175388))
* **layout:** collapse sidebar to icon rail on iPad-width viewports ([#854](https://github.com/green-ecolution/green-ecolution/issues/854)) ([a20a991](https://github.com/green-ecolution/green-ecolution/commit/a20a991d62db758ed13aa86165df429675593262))
* **logging:** stop leaking Keycloak error bodies and email values into logs (GECO-229) ([#839](https://github.com/green-ecolution/green-ecolution/issues/839)) ([b4f9ef8](https://github.com/green-ecolution/green-ecolution/commit/b4f9ef8e3bbbd963d85c3bc9a9cd89c90ad5bf0a))
* **map:** float cluster detail panel over the map with shared dialog chrome ([#859](https://github.com/green-ecolution/green-ecolution/issues/859)) ([3127887](https://github.com/green-ecolution/green-ecolution/commit/3127887598941b9d2624d7c854f6966f23746a0a))
* **map:** make tree/cluster create panels usable on mobile ([#852](https://github.com/green-ecolution/green-ecolution/issues/852)) ([16564c1](https://github.com/green-ecolution/green-ecolution/commit/16564c10cc35c576193ba4ba9b96835f19ee73ac))
* **treecluster:** poll cluster dashboard so watering status updates without reload ([#860](https://github.com/green-ecolution/green-ecolution/issues/860)) ([4f6adaa](https://github.com/green-ecolution/green-ecolution/commit/4f6adaa63c0e8839a8259fe1a7bc843ba017d7fc))

## [0.2.1](https://github.com/green-ecolution/green-ecolution/compare/v0.2.0...v0.2.1) (2026-06-08)


### Bug Fixes

* **auth:** repair token-expiry login flow via OIDC rework (GECO-141) ([#819](https://github.com/green-ecolution/green-ecolution/issues/819)) ([f1ec12f](https://github.com/green-ecolution/green-ecolution/commit/f1ec12f0e5a01f2ccfc324e748c342aa6c813088))
* button position 'Sensor aktivieren' (GECO-136) ([c0dc080](https://github.com/green-ecolution/green-ecolution/commit/c0dc0800e71b95344ef87480d484d4c2bbf08e8f))
* **frontend:** restore pagination on tree list (GECO-129) ([#816](https://github.com/green-ecolution/green-ecolution/issues/816)) ([f55b8c0](https://github.com/green-ecolution/green-ecolution/commit/f55b8c0d1fafecbd976631589ae55aa4faf3842d))
* restore filter function on map, tree and cluster lists (GECO-133) ([#817](https://github.com/green-ecolution/green-ecolution/issues/817)) ([1d26e00](https://github.com/green-ecolution/green-ecolution/commit/1d26e00665ef53f42c475e4c2d8838932ef62ad7))
* **sensor:** populate latest_reading in view_search and view_by_ids (GECO-144) ([#818](https://github.com/green-ecolution/green-ecolution/issues/818)) ([f397eb8](https://github.com/green-ecolution/green-ecolution/commit/f397eb8f89e5b33f48d3f90af1beee9e9b212c06))
* **sensors:** derive sensor connectivity status from reading recency (GECO-132) ([#815](https://github.com/green-ecolution/green-ecolution/issues/815)) ([7d4377f](https://github.com/green-ecolution/green-ecolution/commit/7d4377f27a2051f38db6b5a4167d73d72a06346c))
* **sensors:** rename 'Sensor hinzufügen' to 'Sensor aktivieren' (GECO-135) ([#804](https://github.com/green-ecolution/green-ecolution/issues/804)) ([583e4c7](https://github.com/green-ecolution/green-ecolution/commit/583e4c71d5cb9eefaa8aec470a4b30b91f78bd68))

## [0.2.0](https://github.com/green-ecolution/green-ecolution/compare/v0.1.2...v0.2.0) (2026-06-01)


### Features

* add Rust backend domain layer with entities and DTOs ([9557653](https://github.com/green-ecolution/green-ecolution/commit/95576535f9041a9d5801fa41731347725f4385b1))
* **auth:** wire PKCE end-to-end for the public frontend client ([a6ca10c](https://github.com/green-ecolution/green-ecolution/commit/a6ca10c7de78e6d590d6d562698fff29e3083de2))
* **backend-rs:** add API versioning, region CRUD, and path extraction fix ([9392a0f](https://github.com/green-ecolution/green-ecolution/commit/9392a0f857cfada87165eadb6a28ab2cc26beda9))
* **backend-rs:** add Application startup and configuration ([fcfaf67](https://github.com/green-ecolution/green-ecolution/commit/fcfaf673e15b11bceca5323258d581dcff3922d4))
* **backend-rs:** add Axum HTTP server with Region vertical slice ([d862d0b](https://github.com/green-ecolution/green-ecolution/commit/d862d0b7b77f7279dfcdfb017b242b112163503f))
* **backend-rs:** add empty domain crate to workspace ([f46e2e3](https://github.com/green-ecolution/green-ecolution/commit/f46e2e3b282535e6490a5be662d607f27ec2f3cf))
* **backend-rs:** add EventBus::publish_all default method ([15bf9d4](https://github.com/green-ecolution/green-ecolution/commit/15bf9d43b902d1dba9ff9acf24ff2dda67e83081))
* **backend-rs:** add missing endpoint stubs for info and tree nearest ([fd8e0dd](https://github.com/green-ecolution/green-ecolution/commit/fd8e0ddbe365c161965b9333c8cf31e5e77d7cb6))
* **backend-rs:** add OpenAPI docs for user and plugin endpoints ([433084e](https://github.com/green-ecolution/green-ecolution/commit/433084e48834be04e425a2563f234d13904c2de1))
* **backend-rs:** add OpenAPI path annotations to all handlers ([9a3f5d7](https://github.com/green-ecolution/green-ecolution/commit/9a3f5d769262b946c6e4e6be6a9548bcbd1b886c))
* **backend-rs:** add pagination support for list endpoints ([f0d5e78](https://github.com/green-ecolution/green-ecolution/commit/f0d5e786f56329c7ef15a1ce9d5958034cdebfaa))
* **backend-rs:** add repository traits, DTOs, and idiomatic Rust improvements ([173cbe8](https://github.com/green-ecolution/green-ecolution/commit/173cbe8f6cae753bb3b756cc7fdda65ce26cb793))
* **backend-rs:** add request-id tracing and 5xx error logging ([2f67c4d](https://github.com/green-ecolution/green-ecolution/commit/2f67c4d3a18585f18fa87b4b8251614f329a71e9))
* **backend-rs:** add sensor models, abilities, and lorawan sub-table migration ([c662699](https://github.com/green-ecolution/green-ecolution/commit/c662699e83777785b75865140babfc9bdee61910))
* **backend-rs:** add service layer with event-driven side effects ([9feee5f](https://github.com/green-ecolution/green-ecolution/commit/9feee5fd8cc51bac79bef125157abda81438c647))
* **backend-rs:** add structured tracing and request logging ([da63817](https://github.com/green-ecolution/green-ecolution/commit/da638175f4b772f1a4c4435b03a06cdf5df7bd63))
* **backend-rs:** add TreeReader::by_sensor_id and by_cluster_id ([344b737](https://github.com/green-ecolution/green-ecolution/commit/344b737ba0375fbac94d61a065c40f68bd844321))
* **backend-rs:** add v1 HTTP layer with DTOs, handlers, and routing ([5d2ae08](https://github.com/green-ecolution/green-ecolution/commit/5d2ae087f1136087896b966e0e8ee18f27bef58c))
* **backend-rs:** add validation error and shared value-object foundations ([be2cb13](https://github.com/green-ecolution/green-ecolution/commit/be2cb134d7c59cc3f450d3e8b72daf6496068d9d))
* **backend-rs:** configure OpenAPI server URL per environment ([f1c38b9](https://github.com/green-ecolution/green-ecolution/commit/f1c38b99bfd14eecf53e87d13e0c23fca54d04be))
* **backend-rs:** extend DomainEvent vocabulary with fine-grained tree events ([4028f18](https://github.com/green-ecolution/green-ecolution/commit/4028f183af2bd19e4e418fb576fb48a903e6f961))
* **backend-rs:** implement all CRUD handlers with integration tests ([5981a12](https://github.com/green-ecolution/green-ecolution/commit/5981a12d73284ca0d234e9a5d133efff7ba9fa2d))
* **backend-rs:** implement evaluation handler with integration tests ([1cc0953](https://github.com/green-ecolution/green-ecolution/commit/1cc095368ae824e3bc338ea3b6e73d4e57a59357))
* **backend-rs:** implement info handler with SystemInfoProvider ([e6d53f9](https://github.com/green-ecolution/green-ecolution/commit/e6d53f95467e458d2ea9e047a4a8b301f214cd05))
* **backend-rs:** implement info sub-handlers (map, server, services, statistics) ([bc2d21d](https://github.com/green-ecolution/green-ecolution/commit/bc2d21ded0b44b07846d32db920b8dffd3efd192))
* **backend-rs:** instrument handlers, services and repositories with tracing ([a9dec08](https://github.com/green-ecolution/green-ecolution/commit/a9dec08395b7f9478eaa401cee5384f2e2558523))
* **backend-rs:** integrate utoipa for OpenAPI documentation ([f2960d6](https://github.com/green-ecolution/green-ecolution/commit/f2960d6b80de0d07778dbdeade5c2a3bbcf0c3c8))
* **backend-rs:** keycloak/oidc auth with jwt validation and demo bypass ([51f390b](https://github.com/green-ecolution/green-ecolution/commit/51f390b03439b1f3b4b0cafeed7ea8ebb2dd374a))
* **backend-rs:** move logging and pool config to YAML ([997c2de](https://github.com/green-ecolution/green-ecolution/commit/997c2de939a5802d95c3413f1691505a3ca7b800))
* **backend-rs:** MQTT sensor ingest with auto-link and watering subscriber ([0400825](https://github.com/green-ecolution/green-ecolution/commit/0400825f8f55d835d912d2cc4a64d34e09daa35e))
* **backend-rs:** wire CORS layer with config-driven origins ([5e09ffe](https://github.com/green-ecolution/green-ecolution/commit/5e09ffe352fda5d88d45bcec33d7ef8e107304dd))
* **backend-rs:** wire rust backend into dev stack with migrate binary ([68fa683](https://github.com/green-ecolution/green-ecolution/commit/68fa683a65aa310e8b7fbb01b2cace3747c03b9a))
* **backend:** add nearest-tree API endpoint (GECO-76) ([#750](https://github.com/green-ecolution/green-ecolution/issues/750)) ([0a251b6](https://github.com/green-ecolution/green-ecolution/commit/0a251b62aeb50ecf32f341cee964dd72b27b1746))
* disable routing and plugin features for release ([#794](https://github.com/green-ecolution/green-ecolution/issues/794)) ([730a348](https://github.com/green-ecolution/green-ecolution/commit/730a348bc31ec866050d13d55b404ffbbece2328))
* **domain-wasm:** add crate skeleton and register in workspace ([5b0a2d9](https://github.com/green-ecolution/green-ecolution/commit/5b0a2d95a582918f4e3dd989fadf7a7c567a7300))
* **domain-wasm:** add defaultMessages table for ValidationIssue keys ([a82c8d6](https://github.com/green-ecolution/green-ecolution/commit/a82c8d6b92b934fc9ca61f26f057a5802bc9c86e))
* **domain-wasm:** add frontend package config and shared types ([510ebf3](https://github.com/green-ecolution/green-ecolution/commit/510ebf3108db3b92667d699a0ecbc8b9b985b5ba))
* **domain-wasm:** add RHF resolvers for tree/cluster/vehicle/watering-plan drafts ([536decc](https://github.com/green-ecolution/green-ecolution/commit/536decc7425d6b649223700d64ec19346d15171f))
* **domain-wasm:** add tree draft aggregate validator ([f40fa9a](https://github.com/green-ecolution/green-ecolution/commit/f40fa9a48fc17e44f6f2f1c5cab599e0d0d6552e))
* **domain-wasm:** add tree-cluster draft validator ([e85dddb](https://github.com/green-ecolution/green-ecolution/commit/e85dddb62cee983ffd6a4a48f2ad97ac102a8e7e))
* **domain-wasm:** add vehicle draft validator ([ba10382](https://github.com/green-ecolution/green-ecolution/commit/ba10382248f6e347ba3a2f128526338570876566))
* **domain-wasm:** add watering-plan draft validator ([1c95262](https://github.com/green-ecolution/green-ecolution/commit/1c95262d005392edc1b0727c79418f9ccfa93626))
* **domain-wasm:** map ValidationError to ValidationIssue ([5461f28](https://github.com/green-ecolution/green-ecolution/commit/5461f283572a5f5413a37faafec95499c75afbc6))
* **domain-wasm:** per-value-object field validators ([31766cb](https://github.com/green-ecolution/green-ecolution/commit/31766cbb882355d9197079d8283e38d85fc2c2cf))
* **domain:** add BoundingBox value object ([ad2206e](https://github.com/green-ecolution/green-ecolution/commit/ad2206ef157f6312291cbd33ed0aa487a19043ef))
* **domain:** add ClusterMarker projection ([b3bfc97](https://github.com/green-ecolution/green-ecolution/commit/b3bfc97e2787365ae18a24b7e939941210f70003))
* **domain:** add optional bbox to TreeSearchQuery ([e5e37c9](https://github.com/green-ecolution/green-ecolution/commit/e5e37c9ff86276fb563d1962aef8b4dcf08a7fc6))
* **domain:** add sensor_model module with SensorModel + abilities ([324c090](https://github.com/green-ecolution/green-ecolution/commit/324c090a61cb93507f15142c846e30ecb0f32f19))
* **domain:** add TreeMarker projection ([8e320e6](https://github.com/green-ecolution/green-ecolution/commit/8e320e686902ddf8eae8ea0447331cbfce28dafb))
* **domain:** add view_markers to reader traits ([0945f0b](https://github.com/green-ecolution/green-ecolution/commit/0945f0be93a718a8baeffca845f700bc37b04b79))
* **frontend:** add copy-to-clipboard button for sensor ID in QR scan result ([#747](https://github.com/green-ecolution/green-ecolution/issues/747)) ([e8c11eb](https://github.com/green-ecolution/green-ecolution/commit/e8c11eb256b1c4f80af745af6cce60b7be473147))
* **frontend:** add PWA support with service worker, splash screen and offline handling ([#739](https://github.com/green-ecolution/green-ecolution/issues/739)) ([8e77659](https://github.com/green-ecolution/green-ecolution/commit/8e77659bc4397d8f051f2cfe4ec5b326f068f23d))
* **frontend:** add QR code scanner for sensor identification ([#741](https://github.com/green-ecolution/green-ecolution/issues/741)) ([a76bb82](https://github.com/green-ecolution/green-ecolution/commit/a76bb8221023d2ea505f20b8a1f38b99bb91d13c))
* **frontend:** add tree/cluster marker queries ([935bc89](https://github.com/green-ecolution/green-ecolution/commit/935bc8967b1b2e33b7b2493d2f506bb65ebcbfc2))
* **frontend:** add useViewportBBox hook ([6e5d32c](https://github.com/green-ecolution/green-ecolution/commit/6e5d32c92d807e9302103e2cddb22594162fd431))
* **frontend:** capture GPS location during sensor onboarding ([#742](https://github.com/green-ecolution/green-ecolution/issues/742)) ([ae35fca](https://github.com/green-ecolution/green-ecolution/commit/ae35fcad2455450ad48c4f1e8d44938453ab819e))
* **frontend:** enable React Compiler ([#658](https://github.com/green-ecolution/green-ecolution/issues/658)) ([a2741b8](https://github.com/green-ecolution/green-ecolution/commit/a2741b87232e90485c48d9e0e971e4039bd7dc97))
* **frontend:** redesign debug dashboard with structured card layout ([#748](https://github.com/green-ecolution/green-ecolution/issues/748)) ([093595a](https://github.com/green-ecolution/green-ecolution/commit/093595af7d6afb21d26b4e369b8905dea0ac0c25))
* **frontend:** regenerate backend-client for sensor-models endpoints + handle optional sensor coordinate ([eef3883](https://github.com/green-ecolution/green-ecolution/commit/eef38833a2b8502970b0b3ef2123d45df33551e1))
* **frontend:** regenerate backend-client from Rust backend OpenAPI spec ([dad9346](https://github.com/green-ecolution/green-ecolution/commit/dad93467d96b281bff79faaeca20e82e4bd93e07))
* **frontend:** show nearest trees after sensor GPS capture (GECO-77) ([#751](https://github.com/green-ecolution/green-ecolution/issues/751)) ([3426316](https://github.com/green-ecolution/green-ecolution/commit/34263162901a67b179bcbaee0785a6da24e4ee7c))
* **http:** add /health liveness endpoint outside /api/v1 ([5658a2a](https://github.com/green-ecolution/green-ecolution/commit/5658a2a5ddd21f7cef6d7875f73a34195ef34cbe))
* **http:** add GET /clusters/markers endpoint ([5eec019](https://github.com/green-ecolution/green-ecolution/commit/5eec0191e71c83370329cb112c0ed559f28a220d))
* **http:** add GET /trees/markers endpoint ([2bd7a2a](https://github.com/green-ecolution/green-ecolution/commit/2bd7a2a8843a35d5f6b04baa67ef186d3096dce0))
* **http:** add marker response DTOs ([0c5b1ec](https://github.com/green-ecolution/green-ecolution/commit/0c5b1ec18d6bdd6c07aa7837fab2fe42c4dac23c))
* **http:** sensor create/activate endpoints + sensor models list ([a0af36d](https://github.com/green-ecolution/green-ecolution/commit/a0af36dd5eb65d26db59c84b90d2a3ac904db72c))
* **info:** add system info page with service status and version check ([#638](https://github.com/green-ecolution/green-ecolution/issues/638)) ([64860f8](https://github.com/green-ecolution/green-ecolution/commit/64860f8d6ab36de9dfcd3394821c26997b4c855c)), closes [#69](https://github.com/green-ecolution/green-ecolution/issues/69)
* manual tree selection in sensor activation (GECO-78) ([#800](https://github.com/green-ecolution/green-ecolution/issues/800)) ([be95129](https://github.com/green-ecolution/green-ecolution/commit/be95129becc4b773fbcfcad5ab04203b02d8bca5))
* migrate to uuid v7 ids ([#791](https://github.com/green-ecolution/green-ecolution/issues/791)) ([4812b05](https://github.com/green-ecolution/green-ecolution/commit/4812b0548d89be94a00028559de8038dd31c2533))
* rebuild info endpoint with real data ([#784](https://github.com/green-ecolution/green-ecolution/issues/784)) ([340333f](https://github.com/green-ecolution/green-ecolution/commit/340333fdaa52e50e36f601d832a9aceebd3cb0ff))
* **sensor-wizard:** merge GPS step into tree selection (GECO-130) ([#803](https://github.com/green-ecolution/green-ecolution/issues/803)) ([eeeb120](https://github.com/green-ecolution/green-ecolution/commit/eeeb120e8fa36a272e441484ead811a965f20997))
* **sensor:** add guided assignment wizard with database verification (GECO-79, GECO-64) ([#801](https://github.com/green-ecolution/green-ecolution/issues/801)) ([1f3becc](https://github.com/green-ecolution/green-ecolution/commit/1f3becc969dd5305fff18fc4f434d3df1c38a390))
* **sensor:** redesign sensor detail page ([#785](https://github.com/green-ecolution/green-ecolution/issues/785)) ([657e318](https://github.com/green-ecolution/green-ecolution/commit/657e3185a33972b37d1c5f58dda24e151bc2fe18))
* **server:** expose view_markers on tree and cluster services ([cad0553](https://github.com/green-ecolution/green-ecolution/commit/cad055320d2d0bc1c3aa4058e092c8f6fd36cd6f))
* **server:** graceful config-load error handling ([7370034](https://github.com/green-ecolution/green-ecolution/commit/7370034231c04aa1f95de193ad1121c50b1fcb38))
* **server:** implement GET /v1/trees/nearest endpoint ([579053f](https://github.com/green-ecolution/green-ecolution/commit/579053f050a436e89d870b111ee555e6fee1268f))
* **server:** pg impls of view_markers ([0f18d61](https://github.com/green-ecolution/green-ecolution/commit/0f18d61f07f04395fac40badc57552b1de1c838c))
* **server:** sensor create/activate/ingest service + MQTT dispatch per model ([8975518](https://github.com/green-ecolution/green-ecolution/commit/89755184203de98950d8d65035169a6e54756260))
* **ui:** add date picker component for date input fields ([#673](https://github.com/green-ecolution/green-ecolution/issues/673)) ([1ce260b](https://github.com/green-ecolution/green-ecolution/commit/1ce260b04935711a304e4639dd013b5bc8a95777)), closes [#120](https://github.com/green-ecolution/green-ecolution/issues/120)


### Bug Fixes

* add driving license hierarchy validation and form state reliability ([#674](https://github.com/green-ecolution/green-ecolution/issues/674)) ([59b2629](https://github.com/green-ecolution/green-ecolution/commit/59b262990aeb7c3849650145796992a8d08686b0))
* **api:** derive OpenAPI version from Cargo.toml ([f7ed86c](https://github.com/green-ecolution/green-ecolution/commit/f7ed86c4d638787ca7204f7c29eeaa1f6142e911))
* **api:** drop duplicate /api segment from client URLs ([#792](https://github.com/green-ecolution/green-ecolution/issues/792)) ([0121a23](https://github.com/green-ecolution/green-ecolution/commit/0121a23ca316138620ba67c101acf4852a548079))
* **backend-rs:** add license info to OpenAPI spec for client generation ([878dd9f](https://github.com/green-ecolution/green-ecolution/commit/878dd9fdee65290b1618343b874a76864946b4e9))
* **backend-rs:** fix ListResponse schema, pagination naming, and cluster alias ([080c70f](https://github.com/green-ecolution/green-ecolution/commit/080c70f2ad7405e611d46ba841afc2fe75cb5c0b))
* **backend-rs:** update integration tests for pagination field rename ([bda0f79](https://github.com/green-ecolution/green-ecolution/commit/bda0f79fc2f42b2089726314762ad3e1e663c5b1))
* **backend:** adapt RSA test keygen to rand 0.10 / drop unused rand dep ([91cf430](https://github.com/green-ecolution/green-ecolution/commit/91cf430757d262bdb3fed487cc060ceb805c5e9f))
* **backend:** reject past dates in watering plan create and update ([#662](https://github.com/green-ecolution/green-ecolution/issues/662)) ([b1636eb](https://github.com/green-ecolution/green-ecolution/commit/b1636eba7d0bdb62d7dacf4ef12fa986447c5055)), closes [#642](https://github.com/green-ecolution/green-ecolution/issues/642)
* **ci:** drop --offline + use cargo update -p for Cargo.lock sync ([06a7a6f](https://github.com/green-ecolution/green-ecolution/commit/06a7a6ff871599662c4a8b56a21d353c1affe40c))
* **ci:** ignore wasm-pack output in prettier and pre-build it for Dockerfile test ([c7e3e4f](https://github.com/green-ecolution/green-ecolution/commit/c7e3e4fcb299f3dcb3909e73bbb7ecca1533711c))
* **ci:** shorten commit sha in stage version string ([#793](https://github.com/green-ecolution/green-ecolution/issues/793)) ([2262bad](https://github.com/green-ecolution/green-ecolution/commit/2262bad931cef49ef96d6238123172bdb3acf278))
* **domain-wasm:** add rlib crate-type and drop duplicate serde_json dev-dep ([4bcfc9c](https://github.com/green-ecolution/green-ecolution/commit/4bcfc9cfd956ca76d772f39721fc09d638110ba4))
* **domain-wasm:** expose resolvers as typed factories instead of as Resolver&lt;any&gt; ([0f20ecb](https://github.com/green-ecolution/green-ecolution/commit/0f20ecb790841eb900a339a59f4bc2045d9c3075))
* **domain-wasm:** parameterize resolver types, add TreeForm.provider, expose src directly ([75ab0ad](https://github.com/green-ecolution/green-ecolution/commit/75ab0adf5256682b4938db690d29fbd6a528eac4))
* **domain-wasm:** tolerate string number inputs and surface unparsable as ValidationIssue ([e1c8aa4](https://github.com/green-ecolution/green-ecolution/commit/e1c8aa4e62d142cd5ae3dc79959566e2200bf382))
* **domain-wasm:** use serde derives on domain enums + normalise Date inputs ([e257e89](https://github.com/green-ecolution/green-ecolution/commit/e257e893b8cd3fcd026028c7163870cc5f39a8f1))
* **domain-wasm:** validate vehicle type/status/driving_license fields ([2cb8114](https://github.com/green-ecolution/green-ecolution/commit/2cb8114057a089fbe9eacbcfaa7872c64f9b77f3))
* **frontend:** fix API base path and disable auth for Rust backend ([3142e46](https://github.com/green-ecolution/green-ecolution/commit/3142e46cf1c45d128b3ef4b385eb3544d121d0f9))
* **frontend:** fix save button disabled on finished watering plan ([#663](https://github.com/green-ecolution/green-ecolution/issues/663)) ([ae9b892](https://github.com/green-ecolution/green-ecolution/commit/ae9b892f69edf1344bd90f35529670e34ca10b75)), closes [#641](https://github.com/green-ecolution/green-ecolution/issues/641)
* **frontend:** move bboxRef write into useEffect to satisfy react-hooks/refs ([a116e23](https://github.com/green-ecolution/green-ecolution/commit/a116e23ea01284c2f53324da354108d447ea8a5d))
* **http:** make watering_status filter accept query strings ([4ca2ab8](https://github.com/green-ecolution/green-ecolution/commit/4ca2ab8a8f8f1d2e2fd83161039dfdf0bf647358))
* **k8s:** align stage/demo/prod configs backend env vars ([2262bad](https://github.com/green-ecolution/green-ecolution/commit/2262bad931cef49ef96d6238123172bdb3acf278))
* **k8s:** disable postgres TLS requirement in stage/demo/prod ([2262bad](https://github.com/green-ecolution/green-ecolution/commit/2262bad931cef49ef96d6238123172bdb3acf278))
* **mqtt:** handle real TTN uplinks for GES-1000 ([#802](https://github.com/green-ecolution/green-ecolution/issues/802)) ([fc91dac](https://github.com/green-ecolution/green-ecolution/commit/fc91dacef2c23051c9d1c91fabb6ffb2da2945b1))
* **seeds:** rebuild geometry from lat/lng in proper PostGIS order ([9b16e82](https://github.com/green-ecolution/green-ecolution/commit/9b16e8265619fa9661f3023d2f5f95ae699b1677))


### Performance Improvements

* **frontend:** reduce unnecessary data fetching and fix navbar hover stutter from event bubbling ([#749](https://github.com/green-ecolution/green-ecolution/issues/749)) ([1389ba0](https://github.com/green-ecolution/green-ecolution/commit/1389ba02c23db4ed1ef2e5dbdc0bbc63c2e5d62d))

## [0.1.2](https://github.com/green-ecolution/green-ecolution/compare/v0.1.1...v0.1.2) (2026-02-03)


### Features

* **auth:** allow unauthorized requests to pass through jwt middleware if configured ([#634](https://github.com/green-ecolution/green-ecolution/issues/634)) ([24f61c3](https://github.com/green-ecolution/green-ecolution/commit/24f61c399f4d5d6df695544853705aa5d6383867))
* **auth:** fetch OIDC public key dynamically from JWKS endpoint ([#595](https://github.com/green-ecolution/green-ecolution/issues/595)) ([c43bfc4](https://github.com/green-ecolution/green-ecolution/commit/c43bfc43b1b3b89434701e906d0d00f02783831e))
* **config:** make config file optional, use env vars as primary source ([#594](https://github.com/green-ecolution/green-ecolution/issues/594)) ([75e0851](https://github.com/green-ecolution/green-ecolution/commit/75e0851296430ca6b58d832d62d6bbd513af7b19))
* **filter:** add slider component for planting year filter with dynamic years ([#636](https://github.com/green-ecolution/green-ecolution/issues/636)) ([4b22c79](https://github.com/green-ecolution/green-ecolution/commit/4b22c79e3098792ce73140e2e02b836327eae2a6))
* **ui:** add @green-ecolution/ui package with shared components and Storybook ([#591](https://github.com/green-ecolution/green-ecolution/issues/591)) ([443ce11](https://github.com/green-ecolution/green-ecolution/commit/443ce115d668ea5d495d48a5504f9a46985a04b1))
* **ui:** add filter functionality to map CRUD selection pages ([#637](https://github.com/green-ecolution/green-ecolution/issues/637)) ([c8c5702](https://github.com/green-ecolution/green-ecolution/commit/c8c57028235b22335e3aee5508beb2317bffca1a)), closes [#146](https://github.com/green-ecolution/green-ecolution/issues/146)
* **ui:** migrate components to shared UI package and Tailwind v4 compatibility ([#608](https://github.com/green-ecolution/green-ecolution/issues/608)) ([a78695e](https://github.com/green-ecolution/green-ecolution/commit/a78695e187af770cc1afb3b261fa9c28cc45cff4))


### Bug Fixes

* **frontend:** improve auth token handling with proactive refresh ([#618](https://github.com/green-ecolution/green-ecolution/issues/618)) ([3b74d5a](https://github.com/green-ecolution/green-ecolution/commit/3b74d5afef223cd88470b8fa26675f9ef6e8ec89)), closes [#607](https://github.com/green-ecolution/green-ecolution/issues/607)
* **frontend:** resolve map filter for cluster membership ([#628](https://github.com/green-ecolution/green-ecolution/issues/628)) ([5d860bc](https://github.com/green-ecolution/green-ecolution/commit/5d860bc19905d1d1415545b2369b384a47277f74))
* **frontend:** resolve NaN entity ID on page refresh ([#619](https://github.com/green-ecolution/green-ecolution/issues/619)) ([ec7172b](https://github.com/green-ecolution/green-ecolution/commit/ec7172bdbbd6959ef9d26f9ed9f367a9f5f49a17))
* **seed:** overhaul vehicle seed data with realistic values ([#635](https://github.com/green-ecolution/green-ecolution/issues/635)) ([24a67b6](https://github.com/green-ecolution/green-ecolution/commit/24a67b6583f0e15cc629515e296d3def5e620838)), closes [#630](https://github.com/green-ecolution/green-ecolution/issues/630) [#631](https://github.com/green-ecolution/green-ecolution/issues/631)

## [0.1.1](https://github.com/green-ecolution/green-ecolution/compare/v0.1.0...v0.1.1) (2026-01-11)


### Features

* **ci:** add PR status tracking to GitHub Project ([b68b011](https://github.com/green-ecolution/green-ecolution/commit/b68b011f04c843f3d4342a24d4dfdf515a081153))
* **frontend:** update footer links and add version display ([#586](https://github.com/green-ecolution/green-ecolution/issues/586)) ([adda771](https://github.com/green-ecolution/green-ecolution/commit/adda77152bc6cbd0d396e4c19b18c5ceb7e8aeb2)), closes [#585](https://github.com/green-ecolution/green-ecolution/issues/585)


### Bug Fixes

* **backend:** save description when creating a tree ([#578](https://github.com/green-ecolution/green-ecolution/issues/578)) ([fffbb79](https://github.com/green-ecolution/green-ecolution/commit/fffbb797ee2e66f6c0859e47b730eeb9d7b19a33)), closes [#570](https://github.com/green-ecolution/green-ecolution/issues/570)
* **deploy:** update staging OIDC configuration for Keycloak ([#567](https://github.com/green-ecolution/green-ecolution/issues/567)) ([5804a37](https://github.com/green-ecolution/green-ecolution/commit/5804a37fdac12104143dd8a0472a05048758716b)), closes [#566](https://github.com/green-ecolution/green-ecolution/issues/566)
* **frontend:** convert treeClusterId to number on form submit ([#514](https://github.com/green-ecolution/green-ecolution/issues/514)) ([05890d4](https://github.com/green-ecolution/green-ecolution/commit/05890d413982e847f4a17690da1fae070d926ddc))
* **frontend:** correct form navigation blocker logic to only block unsaved changes ([#517](https://github.com/green-ecolution/green-ecolution/issues/517)) ([04b3114](https://github.com/green-ecolution/green-ecolution/commit/04b311418b9658ed7aa210fd0a823f9d23b93818))
* **frontend:** improve Select component click handling and accessibility ([#524](https://github.com/green-ecolution/green-ecolution/issues/524)) ([7b929be](https://github.com/green-ecolution/green-ecolution/commit/7b929bee1458a04c8d826aa41ac8970400a51319))
* **frontend:** prevent duplicate treecluster selection on rapid clicks ([#580](https://github.com/green-ecolution/green-ecolution/issues/580)) ([9162330](https://github.com/green-ecolution/green-ecolution/commit/916233077e2ea27fc3e6c1803617850001ac7704)), closes [#85](https://github.com/green-ecolution/green-ecolution/issues/85)
* **frontend:** prevent route preloading for login and logout links ([#531](https://github.com/green-ecolution/green-ecolution/issues/531)) ([97f9a23](https://github.com/green-ecolution/green-ecolution/commit/97f9a23d4ceb4bfb7a3546467bd8f070bdfa039f))
* **frontend:** prevent search engine indexing ([#532](https://github.com/green-ecolution/green-ecolution/issues/532)) ([bcd0c70](https://github.com/green-ecolution/green-ecolution/commit/bcd0c706525339bd964db98bdbc09efefb4a0dd7))
* remove component prefix from release tags ([85c2744](https://github.com/green-ecolution/green-ecolution/commit/85c2744cf8fc95a45e701fa7ebdada7165269dcf))


### Performance Improvements

* **frontend:** optimize matchMedia usage with reactive hook ([#533](https://github.com/green-ecolution/green-ecolution/issues/533)) ([258e88c](https://github.com/green-ecolution/green-ecolution/commit/258e88c706dde6060e9e922dc762bc4478eb9521))
* **map:** optimize marker rendering and map interaction performance ([#561](https://github.com/green-ecolution/green-ecolution/issues/561)) ([a653f85](https://github.com/green-ecolution/green-ecolution/commit/a653f85278442e2cc765839cd160ad10b07f9846))

## 0.1.0 (2025-12-29)

### Features

* activate tsc -b on build ([df25477](https://github.com/green-ecolution/green-ecolution/commit/df25477c9ac147f981ca12d9e49b55a8b5834cda))
* add CODEOWNERS ([e66b4ff](https://github.com/green-ecolution/green-ecolution/commit/e66b4ff5b87375e2c9f82425833157b068e7a98f))
* add frontend in compose.app.yaml ([bc21f78](https://github.com/green-ecolution/green-ecolution/commit/bc21f78d06347d4789427c6277bb8500e02051ef))
* change vite config to localhost in proxy route /api-local ([0b1ade5](https://github.com/green-ecolution/green-ecolution/commit/0b1ade57ae4e6e0541d3e95d5eb717bd0ca2f684))
* check in backend api client src ([e9d82ab](https://github.com/green-ecolution/green-ecolution/commit/e9d82abdfbb1781f687b781e8fd70970db8f4575))
* checkin go generated code ([eaf35d3](https://github.com/green-ecolution/green-ecolution/commit/eaf35d314a2f52cce77ce49477c14e3a80761f69))
* direnv use flake only when nix is installed ([ab6d7a1](https://github.com/green-ecolution/green-ecolution/commit/ab6d7a18637e693910d9aa3e01e29640bd2b8649))
* disable eslint rule void return in promises ([9ca4feb](https://github.com/green-ecolution/green-ecolution/commit/9ca4feb90c01883d637f739453ecee2e52c6c5e5))
* embed frontend in binary ([ac835cf](https://github.com/green-ecolution/green-ecolution/commit/ac835cf515a261fb55d6272a5cbc26b957f025ca))
* improve fl seed data ([05b2783](https://github.com/green-ecolution/green-ecolution/commit/05b2783bcb9f7750e5f1d6acfc08c3edaefcb3ed))
* match keycloak user id in realm export with user in seed data ([1917fd7](https://github.com/green-ecolution/green-ecolution/commit/1917fd7fbc62b073b4aded34b9f42065b70671f4))
* merge flake.nix from backend and frontend and build package with nix ([2756a3e](https://github.com/green-ecolution/green-ecolution/commit/2756a3e19013c7f36ab9156aac18cf32aa2f7b21))
* merge flake.nix from backend and frontend and build package with nix ([2756a3e](https://github.com/green-ecolution/green-ecolution/commit/2756a3e19013c7f36ab9156aac18cf32aa2f7b21))
* migrate backend makefile to root and add frontend scripts ([4674c4d](https://github.com/green-ecolution/green-ecolution/commit/4674c4d117984c784639e9bdad942478015f82c6))
* override postgres date types to time.Time ([787b2b9](https://github.com/green-ecolution/green-ecolution/commit/787b2b906c2ae4a441aad258ed1e3348ce20bd8b))
* reduce Dockerfile to only one and add compose.app.yaml to run backend through docker compose ([9134b9b](https://github.com/green-ecolution/green-ecolution/commit/9134b9b9d4fd20f903e2d7f25205af2059a2732e))
* remove unused zustand form store ([7b6758a](https://github.com/green-ecolution/green-ecolution/commit/7b6758acf3f711c17a91d30a1c6ef229ce637d03))
* run infra in compose.yaml at root dir ([0554849](https://github.com/green-ecolution/green-ecolution/commit/05548492ae01d1f139a6b93aa1781196490e9b27))
* set fix version in dockerfile for backend api generator ([d4dbf41](https://github.com/green-ecolution/green-ecolution/commit/d4dbf41dcaf66667fd72f0147ca1f933e98f1f06))
* update .dockerignore ([617b112](https://github.com/green-ecolution/green-ecolution/commit/617b112646766d9143515964913a24121af617be))
* update flake.nix to monorepo and generate dev vm ([ca66ad3](https://github.com/green-ecolution/green-ecolution/commit/ca66ad314b511d807c5db075ae904a2fb0459949))
* update nix flake and add update script ([9041a71](https://github.com/green-ecolution/green-ecolution/commit/9041a7106ec5c08db8ed5001fa97b58160c64d9a))
* update tree cluster formular (create and update) ([d7de41a](https://github.com/green-ecolution/green-ecolution/commit/d7de41af117e469968f987ee8ae36eaa48ce21c4))
* update tree form schema (create and update) ([72b9668](https://github.com/green-ecolution/green-ecolution/commit/72b9668bdc1efa6fa40340990dabf6af6d0d011e))
* update vehicle schema and formular (create and update) ([c5901cf](https://github.com/green-ecolution/green-ecolution/commit/c5901cf13cb291715b05870202939dcba08bd499))
* update wateringplan schema and formular (create, update and update status) ([a027b9d](https://github.com/green-ecolution/green-ecolution/commit/a027b9dec2e40eef46aaf3c19afa2bae0020c883))

### Bug Fixes

* backend docker run ([b8896bd](https://github.com/green-ecolution/green-ecolution/commit/b8896bd47ebe6c6bbb2c0c0313b322ee49a3ba50))
* deploy demo postgres migration docker tag ([7baf810](https://github.com/green-ecolution/green-ecolution/commit/7baf81084442a0e30860fc09e8e59416fdefbba9))
* errors in codebase ([9963740](https://github.com/green-ecolution/green-ecolution/commit/99637409db597688644b6fabca695fce1c469054))
* generate openapi generator go backend client repo id ([243a3e2](https://github.com/green-ecolution/green-ecolution/commit/243a3e24896a22d590a69b4c310f69c5b584cffa))
* keycloak realm import ([3b27635](https://github.com/green-ecolution/green-ecolution/commit/3b2763580f326476e6e960dec29ccc889d1a5f0e))
* local docker compose ([39e6376](https://github.com/green-ecolution/green-ecolution/commit/39e6376d4432b4b4b93cacc05609c28917dd0979))
* only use flake when nix is installed ([a5cfb26](https://github.com/green-ecolution/green-ecolution/commit/a5cfb26d1586fcd1abe892b875b0573c0a0a4f08))
* pgadmin server json file ([c0a3911](https://github.com/green-ecolution/green-ecolution/commit/c0a3911f911d4ad02a69b48b4f516ef79e4f6547))
* pr pipelines ([485cb8f](https://github.com/green-ecolution/green-ecolution/commit/485cb8f8084deeaad99e5d643138feccd00006a0))
* stage deployment missing env ([e4cf8f4](https://github.com/green-ecolution/green-ecolution/commit/e4cf8f4efd2dfc8480ff2ba258eaef6983a55d34))
* use static release-please PR header ([feb906e](https://github.com/green-ecolution/green-ecolution/commit/feb906ee248ed6a8b7416e92b3fed06d99dcece5))
* vehicle type in vroom repository ([a374d8c](https://github.com/green-ecolution/green-ecolution/commit/a374d8cc3c7205a6d75328bd8d6e38a60771ee83))
