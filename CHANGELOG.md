# Changelog

All notable changes to this project are documented in this file.

## Unreleased

## v0.14.0 - 2026-12-24

- chore: increment version to 0.14.0
- docs: add CHANGELOG.md with all released versions
- fix: ignore proselint typography symbol checks requiring utf-8

## v0.13.0 - 2026-12-21

- feat: respect --format in inventory output
- fix: ignore proselint's curly quotes check

## v0.12.0 - 2026-12-03

- fix: limit concurrency to avoid the "too many open files" error

## v0.11.0 - 2026-11-29

- fix: add the missing document start to .markdownlint-cli2.yaml
- feat: add json output format
- fix: generate assets in the profile directory with new Cargo OUT_DIR layout
- fix: resolve omnilint ref from the reusable workflow itself

## v0.10.3 - 2026-09-27

- fix: detect scss/sass/less, jsx/mjs/cjs and tsx/mts/cts files

## v0.10.2 - 2026-09-22

- fix: use valid nix flake ref syntax in omnilint/action workflows

## v0.10.1 - 2026-09-20

## v0.10.0 - 2026-09-13

- docs: add NixOS and home-manager installation instructions
- docs: move GitHub Actions out of usage and refresh examples
- feat: add ignore option to config, with glob support
- build: pin nixpkgs to latest stable (nixos-26.05)
- test: ignore user/system git config in test git repositories
- docs: reorganize README and fix linter table gaps
- build: complete the flake environment with git, python3 and systemd-analyze
- build: upgrade deps and adapt toml-parse linter to toml 1

## v0.9.0 - 2026-09-06

- docs: consolidate and expand the README
- feat: publish a GitHub action that runs omnilint in CI

## v0.8.0 - 2026-09-04

- docs: add module-level documentation for flake8 and yamllint
- feat: add shellcheck linter for .sh/.bash/.dash/.ksh files
- refactor: drop progress line and missing-file notes
- refactor: extract filetype detection into module with tests
- test: add integration tests using fixtures; install linters
- feat: detect filetype from shebang when file has no extension
- feat: include linter name in output
- feat: add ruff as another python linter
- perf: run flake8 and ruff in parallel
- perf: lint all files in parallel
- refactor: share linter stream polling and line parsing
- test: gate linter integration tests behind test-linter-tools feature
- feat: add repository subcommand to lint all git-tracked files
- docs: add documentation to the README
- feat: report missing linters as entries instead of aborting
- refactor: cache missing linters in a Linters manager
- feat: add luacheck linter for Lua files
- feat: add perlcritic linter for Perl files
- feat: add clj-kondo linter for Clojure files
- feat: add hadolint linter for Dockerfiles
- feat: add ktlint linter for Kotlin files
- feat: add swiftlint linter for Swift files
- feat: add sqlfluff linter for SQL files
- refactor: support linters that report findings on stderr
- feat: add markdownlint-cli2 linter for Markdown files
- feat: add xmllint linter for XML files
- feat: add tidy linter for HTML files
- feat: add jq linter for JSON files
- feat: add cppcheck linter for C and C++ files
- feat: add protolint linter for Protobuf files
- feat: add actionlint linter for GitHub Actions workflows
- fix: don't misdetect Dockerfile.* source files as Dockerfiles
- feat: exit with status 1 when issues are found
- feat: add --ignore-missing-linters flag
- feat: add OMNILINT_IGNORE_MISSING_LINTERS environment variable
- build: add linter packages as recommended deps in deb and rpm packaging
- feat: add --format output option with github-workflow format
- feat: add TOML config file support with per-linter disable
- build: ship default /etc/omnilint.toml disabling unavailable linters
- feat: add per-linter path config to override binary location
- feat: add OMNILINT_CONFIG env var support for config file path
- feat: add inventory command showing linter status and versions
- feat: add pylint for Python files
- feat: add staticcheck and go-vet for Go files
- feat: add rubocop for Ruby files
- feat: add stylelint for CSS files
- feat: add chktex for TeX files
- feat: add oxlint for JavaScript and TypeScript files
- refactor: change linter config from disabled to enabled
- refactor: replace ignore_missing_linters/enabled with LinterMode enum
- refactor: split packaging config into deb and rpm variants
- feat: add --config option to pass an omnilint.toml config file
- feat: add nix installation wiring all linters, with ci
- feat: report missing required linters in inventory with error exit code
- refactor: return structured thiserror from run_* functions
- fix: resolve go-vet executable and version in inventory
- refactor: use `Option<LinterMode>` so unset mode inherits global default
- feat: add eslint for JavaScript files
- feat: add mypy for Python files
- feat: add pyright for Python files
- feat: add py_compile syntax checker for Python files
- feat: add statix for Nix files
- feat: add nix-instantiate as parse checker for Nix files
- feat: add systemd-analyze verify for systemd units
- feat: add luac syntax checker for Lua files
- feat: add luau-analyze for Luau files
- feat: add bash syntax checker as fallback for shell scripts
- feat: add zsh syntax checker for .zsh files
- feat: add proselint for Markdown files
- feat: add toml-parse for TOML files
- feat: add json-parse built-in linter
- feat: add xml-parse built-in well-formedness linter
- refactor: replace per-linter boilerplate with shared CommandLinter

## v0.7.0 - 2026-07-26

- feat: add first linter (flake8) with basic infrastructure
- feat: add yamllint linter and extension-based dispatch

## v0.6.0 - 2026-07-19

- feat: upgrade base image to trixie; use LABEL; fix tests
- docs: upgrade examples to use v0.6.0 of omnilint
- fix: use the installed ansible-lint, without the specific local/bin path

## v0.5.2 - 2024-02-18

- Upgrade github actions
- README.md: update version to 0.5.2

## v0.5.1 - 2022-11-13

- Blackify; specify yaml loader; set flake8 line lenth to 88
- Dockefile: update base to debian:bullseye-20221024
- README.md: update version to 0.5.1

## v0.5 - 2022-08-03

- Add a callable github workflow; update version to 0.5

## v0.4 - 2022-05-14

- Upgrade image to use Debian Bullseye as a base, drop python 2
- Dockerfile: pin parent bullseye image to a specific one
- README: update example to 0.4

## v0.3 - 2021-06-05

- Add copyright notices to files

## v0.2 - 2020-07-18

- Add LICENSE reference to all source files
- yapf all python sources
- Add ansible-lint checker

## v0.1 - 2020-01-04

- Initial commit
- Initial Dockerfile and .travis.yml
- README updated with the basic idea
- Add travis badge
- First usable version: shellcheck and python; self-check in travis
- Dockerfile: py3kwarn requires python-wheel
- Use /target as input dir; README improved
- Using a plugin architecture for checkers; reporters as separate entities
- Decrease container verbosity
- Refactor Error class out of standard reporter
- omnilint backend: suppport for identifying checkers through extensions
- New json checker, in pure python
- New yaml checker, in pure python
- Improve documentation
- omnilint-analyse accepts -o flag for output
- bin/omnilint-docker-run: pass arguments to script inside container
- Add output format selection, with json-lines and gcc (default) options
- Unit test infrastructure
- Use "with" contexts for reporters
- Basic test infrastructure
- Add python flake8 checker; some code fixes for flake8
- tests: factored checkers test into another source file
- flake8: fixed subprocess leak with "with"
- Omnilint: no longer open file to analyse twice
- tests: create tmp file with "with" to avoid leaks
- Standard .gitignore
- checker -> checkers; support checkers in subdirs (per-filetype)
- README.md: add TL;DR with travis instructions
- python: move language definition to its own class
- Add first perl checker: perlcritic
- More generic exec_regexes
- README.md: use "name" to label job in travis example
- omnilint-analyse: add --exclude-dir; yapf
- Move default "." path to omnilint-analyse
- Update base image from Debian Stretch to Buster
- Make omnilint run in workdir by default
- Support using -u for UID
- Use -u "$UID" in instructions, doc and scripts
- Dockerfile: setup free su, remove sudo, use "entrypoint"
- README.md: add github action workflow instructions
- Add a minimal action.yml github action description
