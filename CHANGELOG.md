# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Entries are generated from
[Conventional Commits](https://www.conventionalcommits.org/) by release-please and reviewed by a human.

## [0.5.2](https://github.com/Panacota96/rv-imgauth/compare/v0.5.1...v0.5.2) (2026-12-28)


### Bug Fixes

* check a case the same way in every tool ([#55](https://github.com/Panacota96/rv-imgauth/issues/55)) ([36f0057](https://github.com/Panacota96/rv-imgauth/commit/36f00570eb293b0021dbf396b67c9b03b4919803))
* keep the review log and registered paths on the named folder ([#63](https://github.com/Panacota96/rv-imgauth/issues/63)) ([b9ba640](https://github.com/Panacota96/rv-imgauth/commit/b9ba6407fc1542ef83b7ceece839e1bdc2e42afc))

## [0.5.1](https://github.com/Panacota96/rv-imgauth/compare/v0.5.0...v0.5.1) (2026-12-24)


### Bug Fixes

* do not report another file format as an inconsistency ([#53](https://github.com/Panacota96/rv-imgauth/issues/53)) ([ac41604](https://github.com/Panacota96/rv-imgauth/commit/ac4160414c0b72a7e6dd75d47a8189c2f2784204))
* **gui:** end the audit log when the window closes during a run ([#51](https://github.com/Panacota96/rv-imgauth/issues/51)) ([a51f6a8](https://github.com/Panacota96/rv-imgauth/commit/a51f6a8fee43e8575102c653001bcf18d5c2cc19))

## [0.5.0](https://github.com/Panacota96/rv-imgauth/compare/v0.4.4...v0.5.0) (2026-12-23)


### Features

* **gui:** add in-app "How to use" help (R-045) ([#45](https://github.com/Panacota96/rv-imgauth/issues/45)) ([9e3b758](https://github.com/Panacota96/rv-imgauth/commit/9e3b758adc1d5e28988e0b3059a3d13cee7055bc))


### Bug Fixes

* **gui:** never show a run under another case ([#49](https://github.com/Panacota96/rv-imgauth/issues/49)) ([11e52a7](https://github.com/Panacota96/rv-imgauth/commit/11e52a7df04eb63f66c29a3bf8535c412e608d56))
* **gui:** report failed guide launches ([#48](https://github.com/Panacota96/rv-imgauth/issues/48)) ([f68c682](https://github.com/Panacota96/rv-imgauth/commit/f68c6829610d151c763bcde6614afaf241d9e922))
* report dead workers, skipped links and files dropped during a run ([#47](https://github.com/Panacota96/rv-imgauth/issues/47)) ([9587223](https://github.com/Panacota96/rv-imgauth/commit/95872239a598a5a90f609fb5b0c2fd4051382c24))

## [0.4.4](https://github.com/Panacota96/rv-imgauth/compare/v0.4.3...v0.4.4) (2026-12-15)


### Bug Fixes

* **core:** compare log paths case-insensitively on Windows (R-047) ([#42](https://github.com/Panacota96/rv-imgauth/issues/42)) ([30dfb2b](https://github.com/Panacota96/rv-imgauth/commit/30dfb2bdf0c4fc87cf0480a99b669af9e56a072a))
* **gui:** open links in the browser ([#40](https://github.com/Panacota96/rv-imgauth/issues/40)) ([b517922](https://github.com/Panacota96/rv-imgauth/commit/b5179222066e168134b5aa04b3e9b352558dac94))

## [0.4.3](https://github.com/Panacota96/rv-imgauth/compare/v0.4.2...v0.4.3) (2026-12-08)


### Bug Fixes

* **deps:** bump serde_json to 1.0.157 for RUSTSEC-2026-0649/0650 (R-036) ([#38](https://github.com/Panacota96/rv-imgauth/issues/38)) ([adcbb81](https://github.com/Panacota96/rv-imgauth/commit/adcbb819be8ad5b25e942b7f3152f49a8a3e970d))
* **deps:** bump yanked pin-project-lite 0.2.17 to 0.2.19 (R-034) ([#36](https://github.com/Panacota96/rv-imgauth/issues/36)) ([8252052](https://github.com/Panacota96/rv-imgauth/commit/8252052cd9fddd54d22308c7a2940745d03cb936))

## [0.4.2](https://github.com/Panacota96/rv-imgauth/compare/v0.4.1...v0.4.2) (2026-11-25)


### Bug Fixes

* **trust:** accept leap seconds only at 23:59:60; test imprint and nonce bounds ([#33](https://github.com/Panacota96/rv-imgauth/issues/33)) ([7d20a64](https://github.com/Panacota96/rv-imgauth/commit/7d20a6426cd34ead57cea1d286e49a14f76e4eb3))
* **trust:** reject malformed timestamp times instead of panicking; require the nonce ([#31](https://github.com/Panacota96/rv-imgauth/issues/31)) ([1f346fa](https://github.com/Panacota96/rv-imgauth/commit/1f346fab26999c650f7fc19dc36eb1b306757f2a))

## [0.4.1](https://github.com/Panacota96/rv-imgauth/compare/v0.4.0...v0.4.1) (2026-11-24)


### Performance Improvements

* **verify:** stream the audit log instead of holding every entry ([#28](https://github.com/Panacota96/rv-imgauth/issues/28)) ([9004b4f](https://github.com/Panacota96/rv-imgauth/commit/9004b4f468236acc09ba3e476d27d8ec488685f1))

## [0.4.0](https://github.com/Panacota96/rv-imgauth/compare/v0.3.3...v0.4.0) (2026-11-21)


### Features

* **update:** check for a newer release (update-check, start-up banner) ([#26](https://github.com/Panacota96/rv-imgauth/issues/26)) ([3a45d39](https://github.com/Panacota96/rv-imgauth/commit/3a45d39c2a37b63da0c92affab270aa426cf1431))

## [0.3.3](https://github.com/Panacota96/rv-imgauth/compare/v0.3.2...v0.3.3) (2026-11-19)


### Bug Fixes

* **deps:** drop the unmaintained chrono dependency (RUSTSEC-2026-0543); every date written or read is golden-tested byte-identical ([b5e6760](https://github.com/Panacota96/rv-imgauth/commit/b5e67607d5d0b8ac2ed888867db60cd2302d4701))

## [0.3.2](https://github.com/Panacota96/rv-imgauth/compare/v0.3.1...v0.3.2) (2026-11-14)


### Bug Fixes

* **cli:** verify-log re-hashes the outputs the log records ([037718a](https://github.com/Panacota96/rv-imgauth/commit/037718a9d3a271289069b21ab9200d66745eb8e1))
* **core:** late audit entries and redirected run folders cannot hide an edited output ([1d52218](https://github.com/Panacota96/rv-imgauth/commit/1d52218c986d3e803053a3689f526cdd8b46d590))
* **core:** re-hash recorded outputs in verify-case ([dd363e9](https://github.com/Panacota96/rv-imgauth/commit/dd363e9b727c99b7d9188bb3441a01241e5772af))
* verify-log and verify-case re-hash the outputs the audit log records ([652df12](https://github.com/Panacota96/rv-imgauth/commit/652df12ff1f6230ec9c099c1af1dc05bc5550695))

## [0.3.1](https://github.com/Panacota96/rv-imgauth/compare/v0.3.0...v0.3.1) (2026-11-10)


### Bug Fixes

* **security:** patch dependency advisories, blind RSA signing, check advisories in CI ([039aac8](https://github.com/Panacota96/rv-imgauth/commit/039aac87eaf1b49519dfa67f03c3208107739492))
* **security:** patch dependency advisories, blind RSA signing, check advisories in CI ([019a1f1](https://github.com/Panacota96/rv-imgauth/commit/019a1f107a26fc89519d008e536349210611975d))

## [0.3.0](https://github.com/Panacota96/rv-imgauth/compare/v0.2.0...v0.3.0) (2026-11-10)


### Features

* **cli:** describe --json prints the tool's self-description for RV Hub ([32c84f8](https://github.com/Panacota96/rv-imgauth/commit/32c84f87e0f1d22bf10689bbb5c7a1237927a307))
* **gui:** --case-dir DIR presets the case folder when RV Hub launches the app ([dd9f4ab](https://github.com/Panacota96/rv-imgauth/commit/dd9f4abeb863d9b737f620202758f0a1726891a0))


### Bug Fixes

* **packaging:** RV ImgAuth installer gets its own AppId ([658d355](https://github.com/Panacota96/rv-imgauth/commit/658d355f587f851f28dc354b5a3f61686f562cc9))
* **trust:** drive timestamp checks from the audit log; RFC 3161/5280 TSA path rules ([e54044b](https://github.com/Panacota96/rv-imgauth/commit/e54044bc0add7748daafad633525c01852a0aa00))
* **trust:** drive timestamp checks from the audit log; RFC 3161/5280 TSA path rules ([8f94795](https://github.com/Panacota96/rv-imgauth/commit/8f947957a865de6c1213cb3886c9c119e89e4d7a))

## [0.2.0](https://github.com/Panacota96/rv-imgauth/compare/v0.1.0...v0.2.0) (2026-10-28)


### Features

* **cli:** fingerprints learn records software, make/model and the quantization-table digest ([09e95fa](https://github.com/Panacota96/rv-imgauth/commit/09e95fa3447e02e5acb23bc4dff30093c624c55d))
* **cli:** real image analysis end to end: report sections, original preview, review log, samples and oracles ([47dccc1](https://github.com/Panacota96/rv-imgauth/commit/47dccc1c92654ffb3c056d2c00b8d832af199f69))
* **core:** image analysis glue against the frozen image-layer API ([26163fc](https://github.com/Panacota96/rv-imgauth/commit/26163fc0beb14bf54605e82c5b8fb1d617f66cbf))
* **gui:** image viewer (side by side / blended, scaled maps, structure and metadata) and full analysis options ([64fdd0f](https://github.com/Panacota96/rv-imgauth/commit/64fdd0f8600ebf664952e3084d8693cd83138ac6))
* **gui:** map views go to the reviewed run's review log; pin oracle Python packages ([87289fd](https://github.com/Panacota96/rv-imgauth/commit/87289fd5c6909b69b2800c374827dd44fc2c0539))
* **img:** FILE_STRUCTURE_DAMAGED; one expected file per sample shared by the parser and analysis tests ([902feb2](https://github.com/Panacota96/rv-imgauth/commit/902feb253d6531ec6a4b5eaabed1e7de6557761d))
* **img:** freeze the image model, the image-layer API and the finding catalogue ([3c3acca](https://github.com/Panacota96/rv-imgauth/commit/3c3accaf5b192dc2312536c5390fb6cc7ebe812a))
* **img:** JPEG/PNG/WebP/HEIF parsers, metadata readers, baseline coefficient decoder and signals ([6a96345](https://github.com/Panacota96/rv-imgauth/commit/6a9634572d713d9fa0c84a93ef0144ee5d13386b))
* **img:** pixel decoding and the image analyses ([abccc1d](https://github.com/Panacota96/rv-imgauth/commit/abccc1d63bd990fe2b2d6d448b5e54c81a5f1c21))


### Bug Fixes

* PIXELS_NOT_DECODED finding; --max-pixels bounded by the 120 MP hard cap; MPF-only trailers are info; cargo-deny ([74a1410](https://github.com/Panacota96/rv-imgauth/commit/74a14109c218346004cb165f27fceabba87d11b0))

### Highlights

- **Image analysis** of JPEG, HEIC/HEIF, PNG and WebP (by signature or extension), each image in an isolated worker
  process (time and memory limits, no network code; empty network namespace on Linux) that re-hashes the bytes it
  analyses (`EVIDENCE_CHANGED_DURING_ANALYSIS`).
- **Structure**: in-house JPEG marker parser (segment tree without gaps, MPF and trailers), PNG chunk walker with
  the PNG 3rd edition ordering rules, WebP RIFF walker (RFC 9649), HEIF/ISOBMFF box walker with item graph, grid,
  extents and unreferenced bytes; `structure.json` per item.
- **Metadata**: EXIF, XMP with `xmpMM:History`, IPTC-IIM, PNG text and `tIME`, JPEG comments; editor software,
  inconsistent dates and sizes, stripped metadata, Facebook `FBMD` trace, missing MakerNote; `metadata.json` per item.
- **Compression fingerprints**: de-zigzagged quantization tables, exact IJG quality or nearest q with its distance,
  table SHA-256 looked up in the starter, local and extra fingerprint databases; `fingerprints learn | list | export`.
- **Double JPEG compression** from the periodicity of DCT-coefficient histograms (baseline JPEG, in-house Huffman
  decoder).
- **Visual maps** with every parameter recorded and no score: ELA (`--ela-quality`, fixed gain), median residual and
  Mahdian–Saic σ noise maps, JPEG ghosts (`--maps ghosts`, q 50–90, ≤ 24 MP); lossless preview `maps/original.png`.
- **Copy-move** detection with 16×16 block DCT features and shift-vector voting (`--copy-move`).
- **Embedded thumbnail** comparison with `thumbnail-diff.png`.
- **Reference comparison** with known originals (`--reference`, repeatable): "consistent / inconsistent with the
  reference set (n=…)" and a per-property table.
- Finding catalogue in English, Spanish and French (title, what it shows, what it does not prove) and six image
  limitations in every report, including `NO_VALIDATED_ERROR_RATES_YET`.
- Report sections for images (preview, metadata and XMP history, structure, quantization tables, fingerprint
  databases, every map with its parameters, copy-move shifts, reference table); `--item-reports`, `--max-pixels`,
  `--worker-timeout`, `--worker-memory`, `--fingerprints-db`.
- **GUI image viewer**: original and overlay side by side or blended (opacity), synced zoom and pan, map selector,
  pixel readout, digest check of each picture, findings, structure tree and filterable metadata panels.
- **Review log** `review.jsonl`: maps viewed in the GUI after a run (`ui_map_viewed`), hash-chained and anchored to
  the run's `run_finished`; checked by `verify-log` and `verify-case`.
- Case folder (`--case-dir`, `--evidence`, `verify-case`) and one-step intake with RV HashInv (`--intake hashinv`).
- 15 synthetic sample images with exact expected findings; CI oracles (Pillow quantization tables, ExifTool
  metadata, numpy/PyWavelets maps); cargo-fuzz targets for the parsers.
- Documentation rewritten for images: theory (plain language and expert), admissibility (draft pending legal
  review), usage, CLI, GUI, reports, architecture, installation, case folder, forensic audit.
- Run findings when an analysis could not run: `FILE_STRUCTURE_DAMAGED`, `PIXELS_NOT_DECODED`,
  `HEIC_PIXELS_NOT_DECODED`, `ANALYSIS_SKIPPED_SIZE_CAP` (`--max-pixels` up to the 120 MP hard cap).
- Dependency licences checked in CI (cargo-deny; no GPL, AGPL or LGPL).

### Known limitations

- Error rates not yet measured on a validation corpus.
- The bundled starter fingerprint database is empty (version 0).
- HEIC/HEIF pixels are not decoded (structure and metadata only).
- Copy-move finds translated copies only; JPEG ghosts use the (0,0) grid offset only.

## [Unreleased]

### Fixed
- Timestamp verification (`verify-log`, `verify-case`) is driven by the audit log's `timestamp_obtained`
  entries: deleting a token's `timestamp-<SEQ>.json` no longer skips its signature and chain checks (with `--tsa-ca`
  an untrusted TSA passed that way). A recorded token whose `.tsr` or `.json` is missing, or whose metadata disagrees
  with the entry, is a problem (exit 3); a token file that nothing records is checked too, or is a problem when it
  cannot be.
- The TSA certificate's extended key usage must be critical and contain only `id-kp-timeStamping` (RFC 3161 §2.3),
  as in rv-certcheck.
- `--tsa-ca` path validation enforces `pathLenConstraint` (anchor included, self-issued certificates not counted),
  `keyCertSign` for issuers with keyUsage, directoryName name constraints, and rejects unsupported critical
  extensions on any certificate of the path (policy processing and other name forms are not implemented: such
  chains fail closed). Path building tries every candidate issuer and anchor (cross-signed intermediates, renewed
  anchors, self-issued key-rollover intermediates), at most 8 certificates deep, without loops. Tested against 34
  fixture chains cross-checked with `openssl verify -purpose timestampsign` (`tests/fixtures/tsa-chains`).
- Without `--tsa-ca` the token line says "chain not checked" (as the other Rakvor tools), instead of "chain not
  validated".
- Docs: the `openssl ts -verify` cross-check is labelled a signature/chain check; revocation of the TSA certificate
  is never checked by the tool and must be established from CRL/OCSP evidence covering genTime.

Release-please writes each release entry above from the Conventional Commits; changes not yet released are
listed in the open release PR.
