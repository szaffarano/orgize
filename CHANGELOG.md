# Changelog

## [Unreleased]

## [0.12.0](https://github.com/szaffarano/orgize/compare/v0.11.0...v0.12.0)

### ✨ Features


- *(link)* Parse plain links and angle links ([#40](https://github.com/szaffarano/orgize/pull/40)) - ([24e79c1](https://github.com/szaffarano/orgize/commit/24e79c12f0fc33921101dedc7a1a55fb0473fc8b))

### 🐛 Bug Fixes


- *(list)* Require whitespace around the `::` of a list item tag ([#39](https://github.com/szaffarano/orgize/pull/39)) - ([1df74c5](https://github.com/szaffarano/orgize/commit/1df74c58842a709805e163e87805f0dd79b86ab1))
- *(timestamp)* Keep timestamps with items orgize does not know ([#41](https://github.com/szaffarano/orgize/pull/41)) - ([0e8e24a](https://github.com/szaffarano/orgize/commit/0e8e24a01b61b969b340a88e19e04522d76c65e6))


## [0.11.0](https://github.com/szaffarano/orgize/compare/v0.10.0-alpha.13...v0.11.0)

Thanks to [@piotrkwiecinski](https://github.com/piotrkwiecinski) for the contributions in this release.

### ✨ Features


- Parse dynamic blocks and their content ([#33](https://github.com/szaffarano/orgize/pull/33)) - ([c81178b](https://github.com/szaffarano/orgize/commit/c81178b0b4fa6488075c596487d5c8ac166787ee))

### 🐛 Bug Fixes


- *(block)* Split source block switches and parameters like Org ([#32](https://github.com/szaffarano/orgize/pull/32)) - ([0f3c66b](https://github.com/szaffarano/orgize/commit/0f3c66bd89a840bdbee2e315e7c15f227f25a933))
- *(headline)* Accept only the priorities Org accepts ([#36](https://github.com/szaffarano/orgize/pull/36)) - ([a91c887](https://github.com/szaffarano/orgize/commit/a91c8874b036a04445159303aeee54eafc588042))
- *(list)* Stop an empty list item from swallowing the next one ([#37](https://github.com/szaffarano/orgize/pull/37)) - ([3af6546](https://github.com/szaffarano/orgize/commit/3af6546b8ca42ff6f0d470d4f035277ed2b2d6f3))
- *(planning)* Read planning lines with other text on them ([#35](https://github.com/szaffarano/orgize/pull/35)) - ([2210f3b](https://github.com/szaffarano/orgize/commit/2210f3bb20e92326c91b7751a664d18d9a315fcf))
- *(timestamp)* Accept one-digit hours ([#34](https://github.com/szaffarano/orgize/pull/34)) - ([7322e71](https://github.com/szaffarano/orgize/commit/7322e7126baf61fe3177895d1dfe0915105ca044))


## [0.10.0-alpha.13](https://github.com/szaffarano/orgize/compare/v0.10.0-alpha.12...v0.10.0-alpha.13)

### 🐛 Bug Fixes


- *(keyword)* Match affiliated keywords case-insensitively ([#30](https://github.com/szaffarano/orgize/pull/30)) - ([7c75194](https://github.com/szaffarano/orgize/commit/7c751941c68d4dce8cd1450b321bbb07544e4043))
- *(timestamp)* Parse habit repeaters ([#29](https://github.com/szaffarano/orgize/pull/29)) - ([76ec77d](https://github.com/szaffarano/orgize/commit/76ec77d5b9688abef485f15809c739cc95bb6541))

### ⚙️ Miscellaneous Tasks


- Round-trip pinned org-mode and Worg checkouts ([#28](https://github.com/szaffarano/orgize/pull/28)) - ([d4967d5](https://github.com/szaffarano/orgize/commit/d4967d55f3409532de50abab0d00c4abf88d8438))


## [0.10.0-alpha.12](https://github.com/szaffarano/orgize/compare/v0.10.0-alpha.11...v0.10.0-alpha.12)

### ✨ Features


- *(config)* Allow customising headline tag characters ([#21](https://github.com/szaffarano/orgize/pull/21)) - ([351dea5](https://github.com/szaffarano/orgize/commit/351dea5263b27a1df59cdace586ec8efe2268a8b))

### 🐛 Bug Fixes


- *(block)* Don't parse empty contents of greater blocks ([#22](https://github.com/szaffarano/orgize/pull/22)) - ([a3f155b](https://github.com/szaffarano/orgize/commit/a3f155b2f03ffb8c2898a6516c05d98e176feb1b))
- *(headline)* Support multi-digit numeric priorities ([#24](https://github.com/szaffarano/orgize/pull/24)) - ([f27a40b](https://github.com/szaffarano/orgize/commit/f27a40b564d46e63cc717703bf568ad7c786393d))
- *(link)* Allow newlines inside bracket link path ([#20](https://github.com/szaffarano/orgize/pull/20)) - ([34e53bc](https://github.com/szaffarano/orgize/commit/34e53bc03e468ff2eb53fb150c59745311371d8a))
- *(list)* Don't treat '::' inside a link as a list item tag separator ([#25](https://github.com/szaffarano/orgize/pull/25)) - ([af80984](https://github.com/szaffarano/orgize/commit/af8098414bfca1b8e2a7028b78a35990549b8783))
- *(table)* Keep empty cells in standard table rows ([#23](https://github.com/szaffarano/orgize/pull/23)) - ([4aa769a](https://github.com/szaffarano/orgize/commit/4aa769a6255b9e78a98f9ab9c8c994502750e44a))

### Other changes


- *(readme)* Clarify this is a maintained fork of orgize ([#26](https://github.com/szaffarano/orgize/pull/26)) - ([8a0802e](https://github.com/szaffarano/orgize/commit/8a0802ee17cb670c4f5ce571ecac8644d4a5c766))


## [0.10.0-alpha.11](https://github.com/szaffarano/orgize/compare/v0.10.0-alpha.10...v0.10.0-alpha.11)

### 🐛 Bug Fixes


- *(deps)* Update rust crate nom to v8 ([#15](https://github.com/szaffarano/orgize/pull/15)) - ([85bee01](https://github.com/szaffarano/orgize/commit/85bee01f20c2c798d8685985df15d53832ed0b02))
- *(deps)* Update rust crate rowan to 0.17 ([#16](https://github.com/szaffarano/orgize/pull/16)) - ([afcf819](https://github.com/szaffarano/orgize/commit/afcf819c519c5489814e9edc60e564d1b5be252b))

### ⚙️ Miscellaneous Tasks


- Add clippy warnings gate and security audit ([#18](https://github.com/szaffarano/orgize/pull/18)) - ([daa6032](https://github.com/szaffarano/orgize/commit/daa6032e85423188bbb82ecf3273eb8d352384de))

### Other changes


- Point repo references at the szaffarano fork ([#19](https://github.com/szaffarano/orgize/pull/19)) - ([a2ff075](https://github.com/szaffarano/orgize/commit/a2ff0752d57b354e26f71d0ea31d0575932c30ae))

### ⬆️ Dependency updates


- *(deps)* Update dependency js-beautify to v2 ([#14](https://github.com/szaffarano/orgize/pull/14)) - ([addc81c](https://github.com/szaffarano/orgize/commit/addc81c4033df864eb4052f7c7f8b1220004132a))
- *(deps)* Update actions/upload-pages-artifact action to v5 ([#13](https://github.com/szaffarano/orgize/pull/13)) - ([885dcd2](https://github.com/szaffarano/orgize/commit/885dcd27962a40bd3d65d40cb4b597e657fa75b1))
- *(deps)* Update actions/deploy-pages action to v5 ([#12](https://github.com/szaffarano/orgize/pull/12)) - ([85758c6](https://github.com/szaffarano/orgize/commit/85758c6cb1687dad26d25f1b255892979922514a))
- *(deps)* Update actions/configure-pages action to v6 ([#11](https://github.com/szaffarano/orgize/pull/11)) - ([765fcae](https://github.com/szaffarano/orgize/commit/765fcae418956a431aebbd85fc867f9ffe2dbe36))
- *(deps)* Update actions/checkout action to v7 ([#10](https://github.com/szaffarano/orgize/pull/10)) - ([ad30e26](https://github.com/szaffarano/orgize/commit/ad30e260396acb567f02a54462c2ab87bf0c608c))
- *(deps)* Update rust crate criterion to 0.8 ([#9](https://github.com/szaffarano/orgize/pull/9)) - ([26a8afb](https://github.com/szaffarano/orgize/commit/26a8afbb4abd49e562e142cafa144e42bde2937d))

