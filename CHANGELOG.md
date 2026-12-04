# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

## [0.1.1] - 2026-12-04

### Changed

- README: documented `cargo add` installation and added a Mermaid diagram of the saga execution/compensation flow.
- Fixed an invalid crates.io keyword (`distributed-transactions` exceeded the 20-character limit).

## [0.1.0]

### Added

- Initial project scaffold: saga builder/executor, compensation stack, in-memory and Postgres state stores, audit log, crash recovery, and per-step retry policy.
