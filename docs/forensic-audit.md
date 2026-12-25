# Forensic audit trail

Everything RV ImgAuth does is written to `<OUT>/logs/<RUN-ID>/`. The folder is designed so that a second
examiner, months later, can check **what was done, to which files, by whom, with which tool version**, and
whether the record was changed in a way its chain and anchors detect.

| File | Content |
| --- | --- |
| `audit.jsonl` | One JSON object per action, hash-chained (authoritative) |
| `audit.log` | The same actions as readable text (convenience copy) |
| `hashes.csv` | Hash register: `index,path,size,<algo1>[,<algo2>],status,error` |
| `environment.json` | Tool version, compiler, target, every dependency version (incl. `jpeg-encoder` and `zune-jpeg`, which shape the maps), OS, host, OS user, working folder, command line |
| `review.jsonl` | Written only after the run, when maps are viewed in the GUI image viewer: a second hash chain anchored to `run_finished` ([below](#review-log-viewing-after-the-run)) |
| `timestamp-<N>.tsr` / `.json` | RFC 3161 token for the chain head and its readable summary |

## The hash chain

```mermaid
flowchart LR
    G["GENESIS<br/>000…000"] --> E1
    E1["#1 run_started<br/>prev = GENESIS<br/>entry_hash = H1"] --> E2
    E2["#2 environment_recorded<br/>prev = H1<br/>entry_hash = H2"] --> E3
    E3["#3 inputs_resolved<br/>prev = H2<br/>entry_hash = H3"] --> EN["… #N run_finished"]
```

Each entry has: `seq`, `ts_utc`, `run_id`, `actor`, `action`, optional `item`, `details`,
`prev_entry_hash`, `entry_hash`.

```text
entry_hash = SHA-256( canonical JSON of the entry without "entry_hash" )
canonical  = keys sorted at every level, no spaces, UTF-8, integers only
             (Python: json.dumps(e, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
```

Editing a value changes that entry's hash; deleting or re-ordering breaks `seq` and `prev_entry_hash`.
Verify with either implementation:

```bash
rv-imgauth verify-log rakvor-out/logs/<RUN-ID>          # exit 0 intact, 3 broken or an output changed
python tests/verify_chain.py rakvor-out/logs/<RUN-ID>   # independent re-implementation (chain + hashes.csv + recorded outputs)
```

> The chain proves the log is **internally consistent**. On its own it does not prove *when* it was written —
> that is what the trusted timestamp below adds. Storing the final `entry_hash` (printed in the statistics report)
> in your case management system remains good practice.

### Recorded outputs: the files the log vouches for

The chain detects an edited, deleted or reordered *digest* entry in the log; it does not show that the files the digests describe still
have them. `verify-log` (and `verify-case`, for every run) therefore re-hashes every output file the log records
and compares it with every digest recorded for it ([src/core/src/outputs.rs](../src/core/src/outputs.rs), shared
byte-identical by every Rakvor tool):

```mermaid
flowchart LR
    A["audit.jsonl (chain intact)"] --> R["recorded files<br/>path → digests; the latest entry wins"]
    R --> S{"safe relative path,<br/>inside the run folder?"}
    S -- no --> X["problem: rejected, not read"]
    S -- yes --> E{"exists, regular file?"}
    E -- no --> M["problem: missing / replaced"]
    E -- yes --> H{"every recorded<br/>digest equal?"}
    H -- no --> C["problem: changed (named, both digests)"]
    H -- yes --> V["verified"]
```

| Entry | File (run folder) |
| --- | --- |
| `environment_recorded`, `hash_register_written` | `logs/environment.json`, `logs/hashes.csv` |
| `item_reports_written` | `reports/<folder>/<file>` for every file of the item |
| `output_written` (with `file` and `hashes`) | `reports/<file>`: every derived file (maps, `maps/original.png`, `structure.json`, `metadata.json`) |
| `statistics_report_written` | `reports/statistics.json` and every `statistics.<LANG>.html/.pdf` |
| `timestamp_obtained` | not re-hashed here: the token is checked by the timestamp verification below |

A standalone run's folders are `<OUT>/logs/<RUN-ID>` and `<OUT>/reports/<RUN-ID>` (each its own boundary); a
case run's are `<CASE>/runs/<tool>/<RUN-ID>/logs` and `/reports` (the run folder is the boundary). A recorded path
that is absolute, contains `..`, a drive, `\` or `:`, or resolves outside the boundary through a symlink or
junction is rejected and never read. Output: `outputs: N verified of M recorded (algorithms)`, then any file not
re-hashed with the reason. Files the run never recorded (added to the folder later) are not checked, and the
human-readable `audit.log` is a copy that nothing vouches for: read `audit.jsonl`. The review log (`review.jsonl`) is verified by its own chain (below), not re-hashed.

## Trusted timestamp (RFC 3161)

Every run asks a Time-Stamp Authority (TSA) to sign the chain head **just before the statistics report** is
written, so the report can show the result. Default TSA: `http://timestamp.digicert.com` (`--tsa-url` to change).

```mermaid
sequenceDiagram
    participant T as rv-imgauth
    participant L as audit.jsonl
    participant A as TSA (RFC 3161)
    T->>L: … item_reports_written (entry #N)
    T->>A: entry #N hash as message imprint (SHA-256) + nonce
    alt reachable
        A-->>T: signed token (genTime)
        T->>L: timestamp_obtained (covers_seq N, gen_time, tsa, token_sha256)
    else offline
        T->>L: timestamp_pending (reason) — warning on the statistics report
        Note over T: later: rv-imgauth timestamp logs/RUN-ID
    end
    T->>L: statistics_report_written · run_finished
```

- The token is stored next to the log: `timestamp-<N>.tsr` (DER) and `timestamp-<N>.json` (readable summary).
- Offline or air-gapped: the run still completes. When the network is back, `rv-imgauth timestamp <log folder>`
  re-verifies the chain and appends `timestamp_obtained` — earlier entries are never rewritten.
- `verify-log` and `verify-case` check every token the log's `timestamp_obtained` entries record (a missing `.tsr`
  or `.json` is a problem, never a skipped check) and any token file no entry records: its file digest, the TSA status, imprint = stored head, entry `#N` still has
  that hash, and the TSA's CMS signature (signer certificate in the token, ESS binding, message digest, RSA
  signature, critical timeStamping-only EKU). `--tsa-ca <CA bundle>` also validates the certificate path; otherwise
  the output says *chain not checked*. Revocation is never checked ([usage.md](usage.md#6-timestamps)).
- Independent signature/chain check: `openssl ts -verify -digest <head> -in timestamp-<N>.tsr -CAfile <TSA chain>`.
  It does not check revocation (no CRL supplied, no OCSP query): establish the TSA certificate's revocation
  status separately from CRL/OCSP evidence covering genTime (e.g. `openssl verify -crl_check -CRLfile <crl>
  -attime <genTime-epoch> …`, or `rv-certcheck analyze --crl/--ocsp`).
- `--no-timestamp` (or `RV_NO_TIMESTAMP=1`) disables it; tests use a local TSA (`tests/fake_tsa.py`).
- **Limitation:** a timestamp proves the log existed at that time, not that its content is true.

> **CRL dates and `-attime`.** OpenSSL applies `-attime` to the CRL as well, so `openssl verify -crl_check -attime <genTime-epoch>` only works with a CRL whose `thisUpdate`–`nextUpdate` interval contains genTime; a CRL issued after genTime fails with "CRL is not yet valid". To use a later CRL as evidence, check its signature (`openssl crl -in tsa-ca.crl -CAfile <TSA root.pem> -noout -verify`), then look up the TSA certificate's serial in it (`openssl crl -in tsa-ca.crl -noout -text`): absent, or listed with a revocation date after genTime, means not revoked at genTime. A CA may drop expired certificates from its CRLs, so for a TSA certificate that has since expired an absent serial is not conclusive: use a CRL from before its expiry, or an OCSP response archived at stamping time.

## Review log: viewing after the run

The run's chain is closed at `run_finished` (`verify-case` rejects any later entry except `timestamp_obtained`).
What the examiner looks at afterwards in the desktop **image viewer** is still part of the record, so it goes into
`review.jsonl` next to `audit.jsonl`:

```mermaid
flowchart LR
    AN["audit.jsonl #N<br/>run_finished<br/>entry_hash H"] --> R1["review #1 ui_map_viewed<br/>anchor_seq N · anchor_hash H<br/>prev_entry_hash H"]
    R1 --> R2["review #2 ui_map_viewed<br/>prev = hash of #1"]
    R2 --> R3["…"]
```

- Same entry rule as `audit.jsonl` (`seq`, `at_utc`, `actor`, `action`, `run_id`, `details`, `prev_entry_hash`,
  `entry_hash` = SHA-256 of the canonical JSON); the first entry adds `anchor_seq` / `anchor_hash`.
- One `ui_map_viewed` per (item, map, view mode) shown: item name, index, evidence id, map path and kind, mode
  (`side_by_side` or `blend`) and opacity, whether the original was shown, and the map's audited digest.
- The GUI refuses to append to a review log, or to an audit log, that does not verify; it then records the view in
  the next run's audit log and says so on screen.
- `rv-imgauth verify-log <log folder>` and `verify-case` check it: intact chain, first entry anchored to this run's
  `run_finished`, every entry naming this run; a broken review log gives exit 3.
- It is not covered by the run's RFC 3161 token (written before it); keep it with the log folder.

## Signed PDF reports

`--sign-cert examiner.p12` (GUI: *5. Trust → Signing certificate*) signs every PDF — statistics, technical, summary and
custody — with **your own** certificate. The password comes from the environment variable named by
`--sign-pass-env` (default `RV_SIGN_PASSWORD`) or an interactive prompt; it is never written to any log.
The log records `signing_certificate_loaded` with the certificate subject and SHA-256 fingerprint; a wrong password
stops the run (`run_failed`, exit 1) before any evidence is read. HTML and JSON reports are not signed: their
digests are in the audit chain, which is timestamped.

## Chain-of-custody form per item

`--jurisdiction co` (default) writes, for each item, a Colombian *registro de cadena de custodia* in Spanish
(fields of the Fiscalía manual, Ley 906 de 2004); `--jurisdiction fr` a French *fiche de scellé / suivi* in French
(Code de procédure pénale art. 156 ff.). An English version is always added. The form is pre-filled from the run
(case, item, size, both digests, UTC times, tool, examiner, audit entries). Blank cells are left to fill in by
hand: a **persons** table (the examiner, two assistant and two witness rows, each with full name, position —
*cargo* in Colombia, *qualité* in France —, ID document type and number, and signature) and the **transfer** rows
(date and time, delivered by / received by with name, position, ID type and number and signature, purpose,
condition of the packaging). `custody.json` carries the same fields as nullable values (`examiner_identity`,
`assistants`, `witnesses`, `transfers`; schema `schemas/item-custody.schema.json`). This is a working aid, not
legal advice: check it against the current official form.

## Actions recorded

| Action | When | Key details |
| --- | --- | --- |
| `run_started` | first | tool, version, frontend, algorithms, langs, inputs, case |
| `ui_*` | GUI only, before the run | input added/removed, hash selection, languages, recursive, case folder, intake, maps, copy-move, ELA quality, largest image, references, worker limits, fingerprint DB, item reports, start clicked |
| `environment_recorded` | | digests of `environment.json` |
| `inputs_resolved` | | number of items and bytes |
| `item_started` | each item | index, size, modified time |
| `item_hashed` | each item | digests, bytes read, `mtime_unchanged` |
| `item_error` | unreadable item | error message |
| `analysis_started` | each item | isolation (`worker_process` or `in_process`) |
| `evidence_verified_against_case` / `evidence_not_in_case_registry` | each item, with `--case-dir` | match, matched by, expected and actual digests |
| `output_written` / `output_missing` | each derived file | kind (`structure`, `metadata`, `original_preview`, `map`, `partial_output`, `unlisted_output`), path under `items/`, size, digests |
| `item_analyzed` | each item | detected type, extension, findings, status; `analysis`: `image_analysis` status, fingerprint databases (role, name, version, SHA-256, entries), worker outcome (time, limits, network isolation), `evidence_rehash` (second-pass digest vs the first pass) |
| `item_cancelled` / `run_cancelled` | on cancel | processed count |
| `duplicate_group` | after the loop | hash, item indexes |
| `hash_register_written` | | digests of `hashes.csv` |
| `item_reports_written` / `item_reports_skipped` | each item | digests of every report file / skipped with `--item-reports flagged` |
| `signing_certificate_loaded` | with `--sign-cert` | certificate subject and SHA-256 (never the password) |
| `timestamp_obtained` / `timestamp_pending` | before the statistics report | covered entry, head, TSA, genTime, token SHA-256 / reason |
| `statistics_report_written` | | digests of statistics files |
| `run_finished` / `run_failed` | last | totals, severities, elapsed |
| `ui_map_viewed` | after the run, in `review.jsonl` | item, map, mode, opacity, map digest |

## Evidence handling

```mermaid
flowchart LR
    O[("Original media")] -->|write blocker + imaging tool| C[("Verified working copy")]
    C -->|read-only open| T["RV ImgAuth"]
    T --> L["logs/"]
    T --> R["reports/"]
    L & R --> K["Case file<br/>(keep together)"]
```

- Files are opened with read-only access; modification times are compared before and after hashing
  (`mtime_unchanged` in `item_hashed`).
- Folder scans never follow symbolic links or junctions. Each skipped entry produces an
  `input_entry_skipped` audit record with `path` and `kind` (`symlink`, `junction` or `other`).
  The `input_entries_skipped` progress event carries the count and up to three examples.
  `statistics.json` records `totals.input_entries_skipped` separately from errors and findings.
- The tool does not replace imaging tools or write blockers: run it on a verified copy.

## Mapping to ISO/IEC 27037:2012

| 27037 principle / activity | How RV ImgAuth supports it |
| --- | --- |
| Auditability (5.3.2) | Every action logged with actor, UTC time and chain hash; `verify-log` checks the chain and re-hashes every output the log records |
| Repeatability (5.3.3) | `environment.json` records exact tool and dependency versions; same input → same hashes, findings and byte-identical maps |
| Reproducibility (5.3.4) | Independent verifier (`tests/verify_chain.py`) and standard algorithms |
| Justifiability (5.3.5) | Every finding states what it shows and what it does **not** prove; limitations in every report |
| Preservation (spoliation and tampering, 3.19 and 3.21) | Read-only access; hashes of every file and of every report produced |
| Documentation / chain of custody | Hash register, reports, log folder and review log form the record of the examination, including which maps the examiner looked at |

Colombian practice (Ley 906 de 2004, Manual de cadena de custodia) and French practice (Code de procédure
pénale, art. 156 ff. for expertise) both expect the examiner to document the method and preserve integrity;
the log folder plus the reports are that documentation for this step of the examination.

The full requirement-by-requirement mapping (Colombia, France/EU, ISO/IEC 27037/27041/17025, US/UK), with
verification marks, gaps and an examiner checklist, is in [admissibility.md](admissibility.md). Why the chain and
the timestamp work: [theory.md](theory.md#b20-audit-chain-review-log-and-timestamp).

## Trust in timestamps

A timestamp anchors entries only with `--tsa-ca <CA bundle>` (`verify-log` and `verify-case`): anyone can make a token
with a certificate of their own, so without a trusted list the output says `truncation not excluded`. A token whose
signature does not verify when it arrives is not kept; the timestamp stays pending. Only RSA signatures are supported:
with an authority that signs otherwise it stays pending every time.
