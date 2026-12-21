# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.1](https://github.com/Team-MaRo/cc-statusline/compare/0.4.0...0.4.1) (2026-12-21)


### 🐛 Bug Fixes

* **deps:** bump rmcp ([d8d9fb2](https://github.com/Team-MaRo/cc-statusline/commit/d8d9fb29e8098846f04c68da119f970974ba6156))
* **deps:** bump rmcp from 3.15.0 to 3.16.0 in the cargo-non-breaking group ([a000f9c](https://github.com/Team-MaRo/cc-statusline/commit/a000f9c85875906ce2027d4148d52b1fa19dfb40))
* **deps:** bump the cargo-non-breaking group with 2 updates ([66d3e02](https://github.com/Team-MaRo/cc-statusline/commit/66d3e0263a2c9c738076c9cf0eacbdf79c4a3675))

## [0.4.0](https://github.com/Team-MaRo/cc-statusline/compare/0.3.0...0.4.0) (2026-12-20)


### ✨ Features

* read the auto-compact window from Claude Code's settings ([c6abb4b](https://github.com/Team-MaRo/cc-statusline/commit/c6abb4b7b6dea8b22a45e504fdc2568e02daa886))


### 📚 Documentation

* describe the homebrew package as a cask ([a5d2de7](https://github.com/Team-MaRo/cc-statusline/commit/a5d2de7409cbd9be8e2a8914f7ab3f2215a70121))

## [0.3.0](https://github.com/Team-MaRo/cc-statusline/compare/0.2.0...0.3.0) (2026-12-03)


### ✨ Features

* default 1M context to a 400k auto-compact window, add override ([c83d286](https://github.com/Team-MaRo/cc-statusline/commit/c83d286e9582e7447a82fd9af95fba283300475a))


### 🐛 Bug Fixes

* judge resumed chats by history and share the compact window with MCP ([ecd02bf](https://github.com/Team-MaRo/cc-statusline/commit/ecd02bf1583ae845b90f75ab84e9680309890159))
* raise auto-compact reserve to 33k for usable context budget ([2ebaaa9](https://github.com/Team-MaRo/cc-statusline/commit/2ebaaa9bcaca6f56e94a2f073eea60def663560b))


### 📚 Documentation

* add arc42 architecture overview, move architecture out of AGENTS.md ([37d9c4b](https://github.com/Team-MaRo/cc-statusline/commit/37d9c4b155f485b3962bf3e88ccf2bc6cfb7b86a))
* record architecture decisions as MADR records ([b9edad3](https://github.com/Team-MaRo/cc-statusline/commit/b9edad3b6c371e09b43a2a44e0eda0512ba946eb))

## [0.2.0](https://github.com/Team-MaRo/cc-statusline/compare/0.1.2...0.2.0) (2026-09-25)


### ✨ Features

* read effort level from statusline input instead of settings.json ([6a1d09b](https://github.com/Team-MaRo/cc-statusline/commit/6a1d09bf2bca10e53d9c6e079d833e7dd7f4ae49))


### 🐛 Bug Fixes

* adapt MCP server to rmcp 2.1.0 Content rename ([37342a6](https://github.com/Team-MaRo/cc-statusline/commit/37342a6019e37c8930889ff922c5b78b7c98115f))
* derive usable context budget from a constant 20k reserve ([af948bc](https://github.com/Team-MaRo/cc-statusline/commit/af948bc6cc98aad60663780bbfe46712dc17041a))
* replace deprecated rmcp ServerInfo with ServerConfig ([f6fa31e](https://github.com/Team-MaRo/cc-statusline/commit/f6fa31eb15fa71038e04463f0d28b919165a949b))


### 📚 Documentation

* move ΣTokens next to context in recommended statusline config ([2f5509f](https://github.com/Team-MaRo/cc-statusline/commit/2f5509fad11ae2f95784003975e1edddaee65328))

## [0.1.2](https://github.com/Team-MaRo/cc-statusline/compare/0.1.1...0.1.2) (2026-06-22)


### 🐛 Bug Fixes

* **ci:** group dependabot updates by ecosystem ([a83dd71](https://github.com/Team-MaRo/cc-statusline/commit/a83dd715d7c6a0d551cbc673ff5f4a3070d38f93))

## [0.1.1](https://github.com/Team-MaRo/cc-statusline/compare/0.1.0...0.1.1) (2026-06-21)


### 🐛 Bug Fixes

* add missing permission for workflow & wrong secret used ([3bde1cd](https://github.com/Team-MaRo/cc-statusline/commit/3bde1cda99fdb68c84b6860316afb5ca987025be))

## [0.1.0](https://github.com/Team-MaRo/cc-statusline/compare/0.1.0...0.1.0) (2026-06-21)


### ✨ Features

* Initial commit - customizable Claude Code statusline ([f31bb95](https://github.com/Team-MaRo/cc-statusline/commit/f31bb95f2b01e3f93274231714ed1ef0d65c4a67))
