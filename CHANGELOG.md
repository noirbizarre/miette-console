# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0](https://github.com/noirbizarre/miette-console/compare/0.2.0..0.3.0) - 2027-01-01

### 🏗️ Build

- **deps**  🚨 **breaking** Update console-colors to 0.3 ([#26](https://github.com/noirbizarre/miette-console/issues/26)) - ([0a88b9c](https://github.com/noirbizarre/miette-console/commit/0a88b9c33384ad3b7fc0201e09a1fdb00c113b45))

## [0.2.0](https://github.com/noirbizarre/miette-console/compare/0.1.0..0.2.0) - 2026-12-31

### 💫 Features

-  🚨 **breaking** Decide when reports are colored with console-colors ([#24](https://github.com/noirbizarre/miette-console/issues/24)) - ([1a1b705](https://github.com/noirbizarre/miette-console/commit/1a1b70572ec27c035cbfe5a55a7f5ac5a7e61dbf))

### 🔨 Refactor

- Name label styles after labels - ([46669e0](https://github.com/noirbizarre/miette-console/commit/46669e0bf07458bccbc4a35500e7a61a2ae8fbed))

### 📚 Documentation

- Explain the two forms of a read failure - ([2561fef](https://github.com/noirbizarre/miette-console/commit/2561fef71d1d5a1b0cf691a0c7503d6fbcf20687))
- Install the latest version when migrating - ([10c43c9](https://github.com/noirbizarre/miette-console/commit/10c43c9eba11a53a95625b60ee2bb9422733a8c0))
- Describe which text a formatter receives - ([58a8449](https://github.com/noirbizarre/miette-console/commit/58a84491b486ae29f8ffebe7317c009f7352da5a))
- Tell how source code shows terminal sequences - ([97b821e](https://github.com/noirbizarre/miette-console/commit/97b821e3e1c05e2b1d500e70a83c9325c0ae7265))
- Explain how the syntax is selected - ([fa2a6c9](https://github.com/noirbizarre/miette-console/commit/fa2a6c92fe956ef6dc35ee4a3ba6b095dd1c2c5b))
- Document the screenshot task - ([42f46a0](https://github.com/noirbizarre/miette-console/commit/42f46a01cbe862f578f503fcd0f7f2181d901fcf))
- Correct what a snippet holds - ([804d43d](https://github.com/noirbizarre/miette-console/commit/804d43dd0c6517f05b9e61e9c31d1d1eb3f78bcd))
- Except marked text from the color invariant - ([4f6b473](https://github.com/noirbizarre/miette-console/commit/4f6b4730441db81e0de6fac35646e93f4eebf284))

### 🧪 Tests

- List the corrected positions of narrated labels - ([64d10fe](https://github.com/noirbizarre/miette-console/commit/64d10fe2407b1ed2acdc81c3bcc33e088b43a8c6))

### 🧹 Chores

- Ignore CLICOLOR in the screenshot - ([050331a](https://github.com/noirbizarre/miette-console/commit/050331a613be606f56d26eeb8eb00f32ff7b4722))
- Update the rust.tpl template - ([d1105fd](https://github.com/noirbizarre/miette-console/commit/d1105fdc041795c284c560cef326d806ef113173))
- Lock vhs for the screenshot task - ([f1b9ff2](https://github.com/noirbizarre/miette-console/commit/f1b9ff2a1ec47d53aff7352783b2977950b5252d))

### Tpl

- Render rust at main - ([8bf2280](https://github.com/noirbizarre/miette-console/commit/8bf22807949b8a16c2ae034c637cf4aaf7e9653e))

## 0.1.0 - 2026-12-30

### 💫 Features

- Add a panic hook and an optional syntect highlighter ([#5](https://github.com/noirbizarre/miette-console/issues/5)) - ([855cbda](https://github.com/noirbizarre/miette-console/commit/855cbdac8be65bc2727eb3bdd0a0fbd76f5fcd62))
- Customize styles, semantic roles, prose and source code ([#4](https://github.com/noirbizarre/miette-console/issues/4)) - ([ededf5c](https://github.com/noirbizarre/miette-console/commit/ededf5c17122ec2f9d76f37dd2ec8a6329c2c7ef))
- Render diagnostics with the layout of fancy and console styles ([#3](https://github.com/noirbizarre/miette-console/issues/3)) - ([3ead634](https://github.com/noirbizarre/miette-console/commit/3ead634eb00d8ea4279f995c85dffd4efea3a343))

### 🐛 Bug Fixes

- Describe causes in full without drawings ([#18](https://github.com/noirbizarre/miette-console/issues/18)) - ([2e37676](https://github.com/noirbizarre/miette-console/commit/2e37676563875ba4bf23fd40a30ffb8ef14fa49a))
- Keep backticks that may belong to the text ([#19](https://github.com/noirbizarre/miette-console/issues/19)) - ([ca3b4b0](https://github.com/noirbizarre/miette-console/commit/ca3b4b0feb6ca141cc24f0310e45d2730a98ad93))
- Do not abort when a panic cannot be written to stderr ([#13](https://github.com/noirbizarre/miette-console/issues/13)) - ([22099f5](https://github.com/noirbizarre/miette-console/commit/22099f5a2155ef8eacd8b8c32329eef699970d8d))
- Select Unicode drawings like fancy ([#12](https://github.com/noirbizarre/miette-console/issues/12)) - ([5ba4430](https://github.com/noirbizarre/miette-console/commit/5ba443041a775a62d3522272fb5847a478a3ee4a))

### 🔨 Refactor

- Rename MietteConsoleHandler to ConsoleHandler ([#11](https://github.com/noirbizarre/miette-console/issues/11)) - ([277b233](https://github.com/noirbizarre/miette-console/commit/277b2333721b1180d16c30ec49998dca69b888ce))

### 📚 Documentation

- Show only the report in the README image ([#20](https://github.com/noirbizarre/miette-console/issues/20)) - ([e3aad16](https://github.com/noirbizarre/miette-console/commit/e3aad16ad5d2406b6e22cbed98f3ef9607b49f3c))
- Show a colored report in the README ([#15](https://github.com/noirbizarre/miette-console/issues/15)) - ([08a4f56](https://github.com/noirbizarre/miette-console/commit/08a4f56afc1073bb81cca23826d78cef0e9f3b94))

### 🧪 Tests

- Name the right file in the parity comment ([#14](https://github.com/noirbizarre/miette-console/issues/14)) - ([51ab913](https://github.com/noirbizarre/miette-console/commit/51ab913e15a90bae46eb246960a2b3a63b84f79e))

### 🧹 Chores

- Set up the crate dependencies, README and tool lockfile - ([2ff387e](https://github.com/noirbizarre/miette-console/commit/2ff387eff678c2646f385e023c5f0cc93c58a995))
- Bootstrap the project from rust.tpl - ([85697e8](https://github.com/noirbizarre/miette-console/commit/85697e87dc5d2e9b000176364adb5beb9648510e))

### Tpl

- Render rust at main - ([6d8528d](https://github.com/noirbizarre/miette-console/commit/6d8528d7e6bc91f6ff12487f662d3f653bce1008))

## ❤️ New Contributors

* @noirbizarre made their first contribution in [#20](https://github.com/noirbizarre/miette-console/pull/20)
