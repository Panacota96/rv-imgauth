//! End-to-end tests of the rv-imgauth binary: the contract every Rakvor CLI must meet.

use assert_cmd::Command;
use predicates::prelude::*;
use rv_imgauth_core::{CASE_ROLE, CaseRole, HashAlgo, RunConfig, run};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

const TOOL: &str = rv_imgauth_core::TOOL_NAME;

fn bin() -> Command {
    let mut c = Command::cargo_bin("rv-imgauth").unwrap();
    c.env("RV_NO_TIMESTAMP", "1"); // offline by default; trust_* tests use a local test TSA
    c
}

/// The fake TSA process, killed when dropped, so a failing assertion cannot leave it running. An orphaned
/// server keeps the test's inherited stderr open: under `cargo test | tee` (CI) the step then never ends.
struct TsaServer(std::process::Child);

impl Drop for TsaServer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts tests/fake_tsa.py (needs Python with pyhanko). Returns None to skip when unavailable.
fn test_pki(dir: &Path) -> Option<(TsaServer, String)> {
    let py = std::env::var("RV_TEST_PYTHON").unwrap_or_else(|_| "python3".into());
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fake_tsa.py");
    let ok = std::process::Command::new(&py)
        .args(["-c", "import pyhanko"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        eprintln!(
            "skipping trust test: {} has no pyhanko (pip install pyhanko)",
            py
        );
        return None;
    }
    let mut server = TsaServer(
        std::process::Command::new(&py)
            .arg(&script)
            .arg("serve")
            .arg(dir)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .ok()?,
    );
    let mut line = String::new();
    use std::io::BufRead;
    std::io::BufReader::new(server.0.stdout.take()?)
        .read_line(&mut line)
        .ok()?;
    Some((server, line.trim().to_string()))
}

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/inventory")
}

fn only_dir(p: &Path) -> PathBuf {
    std::fs::read_dir(p)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path()
}

#[test]
fn help_has_every_required_section() {
    let out = bin().args(["analyze", "--help"]).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    for section in [
        "DESCRIPTION:",
        "Options:",
        "EXAMPLES:",
        "EXIT CODES:",
        "FILES WRITTEN:",
        "FORENSIC NOTES:",
    ] {
        assert!(text.contains(section), "missing {}", section);
    }
    for flag in [
        "--input",
        "--input-list",
        "--recursive",
        "--hash",
        "--out",
        "--lang",
        "--actor",
        "--case",
        "--progress",
        "--case-dir",
        "--evidence",
    ] {
        assert!(text.contains(flag), "missing {}", flag);
    }
    // every option documents a default and an example
    assert!(
        text.matches("Default:").count() >= 9,
        "each option needs a Default: line"
    );
    assert!(
        text.matches("Example:").count() >= 9,
        "each option needs an Example: line"
    );
}

#[test]
fn three_hash_algorithms_are_a_usage_error() {
    bin()
        .args(["analyze", "-i", "."])
        .args(["--hash", "md5,sha1,sha256"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("at most 2"));
}

#[test]
fn unknown_language_and_algorithm_are_usage_errors() {
    bin()
        .args(["analyze", "-i", ".", "--lang", "de"])
        .assert()
        .code(2);
    bin()
        .args(["analyze", "-i", ".", "--hash", "crc32"])
        .assert()
        .code(2);
}

#[test]
fn missing_input_is_a_runtime_error_and_is_audited() {
    let out = tempfile::tempdir().unwrap();
    bin()
        .args(["analyze", "-i", "does-not-exist", "-o"])
        .arg(out.path())
        .args(["--progress", "none"])
        .assert()
        .code(1);
    let log = only_dir(&out.path().join("logs")).join("audit.jsonl");
    let text = std::fs::read_to_string(log).unwrap();
    assert!(text.contains("\"run_failed\""));
}

#[test]
fn bulk_scan_writes_reports_logs_and_verifiable_chain() {
    let out = tempfile::tempdir().unwrap();
    bin()
        .args(["analyze", "-i"])
        .arg(sample())
        .args([
            "--hash",
            "sha256,blake3",
            "--lang",
            "all",
            "--case",
            "T-1",
            "--actor",
            "ci",
            "--progress",
            "none",
            "-o",
        ])
        .arg(out.path())
        .assert()
        .code(0)
        .stdout(predicate::str::contains("items: 3"));
    let logs = only_dir(&out.path().join("logs"));
    let reports = only_dir(&out.path().join("reports"));
    for f in ["audit.jsonl", "audit.log", "hashes.csv", "environment.json"] {
        assert!(logs.join(f).is_file(), "{}", f);
    }
    for l in ["en", "es", "fr"] {
        for ext in ["html", "pdf"] {
            assert!(reports.join(format!("statistics.{}.{}", l, ext)).is_file());
        }
    }
    let items: Vec<_> = std::fs::read_dir(reports.join("items")).unwrap().collect();
    assert_eq!(items.len(), 3, "one folder per item");
    for item in items {
        let d = item.unwrap().path();
        for f in [
            "technical.json",
            "summary.json",
            "technical.es.pdf",
            "summary.fr.html",
        ] {
            assert!(d.join(f).is_file(), "{} in {}", f, d.display());
        }
        let pdf = std::fs::read(d.join("technical.en.pdf")).unwrap();
        assert!(pdf.starts_with(b"%PDF-") && pdf.ends_with(b"%%EOF\n"));
    }
    bin()
        .arg("verify-log")
        .arg(&logs)
        .assert()
        .code(0)
        .stdout(predicate::str::contains("chain intact"));

    // Every output the log records is re-hashed: an edited report or a deleted one is a problem (exit 3).
    // The analysis outputs (output_written with `hashes`) are checked in tests/analyze.rs.
    let ok = bin().arg("verify-log").arg(&logs).assert().code(0);
    let text = String::from_utf8_lossy(&ok.get_output().stdout).into_owned();
    let line = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("outputs: "))
        .expect("outputs line");
    let (verified, rest) = line.split_once(" verified of ").unwrap();
    assert_eq!(
        rest,
        format!("{} recorded (blake3, sha256)", verified),
        "every recorded output verified, none skipped"
    );
    assert!(verified.parse::<usize>().unwrap() > 7 * 3, "{}", line);
    let item = std::fs::read_dir(reports.join("items"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name()
        .to_string_lossy()
        .into_owned();
    let technical = reports.join("items").join(&item).join("technical.json");
    let saved = std::fs::read(&technical).unwrap();
    std::fs::write(&technical, b"{\"edited\": true}\n").unwrap();
    let stats = reports.join("statistics.json");
    std::fs::rename(&stats, out.path().join("moved.json")).unwrap();
    bin().arg("verify-log").arg(&logs).assert().code(3).stdout(
        predicate::str::contains(format!(
            "output reports/items/{}/technical.json: blake3 differs from audit entry #",
            item
        ))
        .and(predicate::str::contains(
            "output reports/statistics.json: missing",
        ))
        .and(predicate::str::contains("1 missing, 1 changed")),
    );
    std::fs::write(&technical, saved).unwrap();
    std::fs::rename(out.path().join("moved.json"), &stats).unwrap();
    bin().arg("verify-log").arg(&logs).assert().code(0);

    // Tampering with one entry is detected.
    let p = logs.join("audit.jsonl");
    let text = std::fs::read_to_string(&p).unwrap();
    std::fs::write(
        &p,
        text.replacen("\"actor\":\"ci\"", "\"actor\":\"mallory\"", 1),
    )
    .unwrap();
    bin()
        .arg("verify-log")
        .arg(&p)
        .assert()
        .code(3)
        .stdout(predicate::str::contains("BROKEN"));
}

#[test]
fn jsonl_progress_is_one_event_per_line_with_elapsed_time() {
    let out = tempfile::tempdir().unwrap();
    let o = bin()
        .args(["analyze", "-i"])
        .arg(sample())
        .args(["--progress", "jsonl", "-o"])
        .arg(out.path())
        .output()
        .unwrap();
    let text = String::from_utf8(o.stdout).unwrap();
    let events: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).expect("valid JSON line"))
        .collect();
    assert_eq!(events.first().unwrap()["event"], "run_started");
    assert_eq!(events.last().unwrap()["event"], "run_finished");
    let elapsed: Vec<u64> = events
        .iter()
        .filter(|e| e["event"] == "progress")
        .map(|e| e["elapsed_ms"].as_u64().unwrap())
        .collect();
    assert!(
        !elapsed.is_empty() && elapsed.windows(2).all(|w| w[0] <= w[1]),
        "elapsed_ms must be monotonic"
    );
}

#[test]
fn evidence_is_not_modified() {
    let ev = tempfile::tempdir().unwrap();
    let f = ev.path().join("a.bin");
    std::fs::write(&f, b"evidence").unwrap();
    let before = std::fs::metadata(&f).unwrap().modified().unwrap();
    let out = tempfile::tempdir().unwrap();
    bin()
        .args(["analyze", "-i"])
        .arg(&f)
        .args(["--progress", "none", "-o"])
        .arg(out.path())
        .assert()
        .code(0);
    assert_eq!(std::fs::read(&f).unwrap(), b"evidence");
    assert_eq!(std::fs::metadata(&f).unwrap().modified().unwrap(), before);
}

#[test]
fn executable_under_another_name_exits_3() {
    let ev = tempfile::tempdir().unwrap();
    std::fs::write(ev.path().join("invoice.pdf"), b"MZ\x90\x00\x03\x00\x00\x00").unwrap();
    let out = tempfile::tempdir().unwrap();
    bin()
        .args(["analyze", "-i"])
        .arg(ev.path())
        .args(["--progress", "none", "-o"])
        .arg(out.path())
        .assert()
        .code(3);
}

#[test]
fn custody_form_has_identification_fields_for_both_jurisdictions() {
    let ev = tempfile::tempdir().unwrap();
    std::fs::write(ev.path().join("notes.txt"), b"plain text evidence").unwrap();
    for (j, lang, words) in [
        (
            "co",
            "es",
            [
                "Cargo",
                "Tipo de documento de identidad",
                "Testigo",
                "Auxiliar",
            ],
        ),
        (
            "fr",
            "fr",
            [
                "Qualité / fonction",
                "Type de pièce d'identité",
                "Témoin",
                "Assistant",
            ],
        ),
    ] {
        let out = tempfile::tempdir().unwrap();
        bin()
            .args(["analyze", "-i"])
            .arg(ev.path())
            .args([
                "--jurisdiction",
                j,
                "--actor",
                "Ana Ruiz",
                "--progress",
                "none",
                "-o",
            ])
            .arg(out.path())
            .assert()
            .code(0);
        let item = only_dir(&only_dir(&out.path().join("reports")).join("items"));
        let html = std::fs::read_to_string(item.join(format!("custody.{}.html", lang))).unwrap();
        let html = html
            .replace("&#x27;", "'")
            .replace("&#39;", "'")
            .replace("&#x2f;", "/");
        for w in words {
            assert!(html.contains(w), "{} form lacks {:?}", j, w);
        }
        let en = std::fs::read_to_string(item.join("custody.en.html"))
            .unwrap()
            .replace("&#x2f;", "/");
        for w in [
            "Position / capacity",
            "ID document type",
            "ID document number",
            "Witness",
            "Assistant",
            "Examiner: Ana Ruiz",
        ] {
            assert!(en.contains(w), "{} English form lacks {:?}", j, w);
        }
        let pdf = std::fs::read(item.join(format!("custody.{}.pdf", lang))).unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        let json: serde_json::Value =
            serde_json::from_slice(&std::fs::read(item.join("custody.json")).unwrap()).unwrap();
        assert_eq!(json["examiner_identity"]["name"], "Ana Ruiz");
        for k in ["position", "id_type", "id_number"] {
            assert!(json["examiner_identity"][k].is_null(), "{}", k);
        }
        assert_eq!(json["assistants"], serde_json::json!([]));
        assert_eq!(json["witnesses"], serde_json::json!([]));
    }
}

#[test]
fn self_test_passes() {
    bin()
        .arg("self-test")
        .assert()
        .code(0)
        .stdout(predicate::str::contains("FAIL").not());
}

#[test]
fn usage_doc_matches_help() {
    let generated = bin().arg("docs-cli").output().unwrap().stdout;
    let doc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/usage-cli.md");
    let committed = std::fs::read(&doc).unwrap_or_default();
    assert!(
        committed == generated,
        "docs/usage-cli.md is out of date: run `cargo run -p rv-imgauth-cli -- docs-cli > docs/usage-cli.md`"
    );
}

/// Review (sidecar bypass): a copy of `logs` without its timestamp-*.json files. The audit log's
/// timestamp_obtained entries still name the tokens, so the missing metadata is a problem and the tokens are
/// still checked: with another CA bundle the chain is still refused.
fn sidecar_deletion_is_detected(logs: &Path, good_ca: &Path, other_ca: &Path) {
    let copy = tempfile::tempdir().unwrap();
    for e in std::fs::read_dir(logs).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_file() && !(name.starts_with("timestamp-") && name.ends_with(".json")) {
            std::fs::copy(&p, copy.path().join(&name)).unwrap();
        }
    }
    for ca in [good_ca, other_ca] {
        bin()
            .arg("verify-log")
            .arg(copy.path())
            .arg("--tsa-ca")
            .arg(ca)
            .assert()
            .code(3)
            .stdout(predicate::str::contains("metadata"));
    }
    bin()
        .arg("verify-log")
        .arg(copy.path())
        .arg("--tsa-ca")
        .arg(other_ca)
        .assert()
        .code(3)
        .stdout(predicate::str::contains("chain not validated"));
    bin().arg("verify-log").arg(copy.path()).assert().code(3);
}

/// The token checked from its metadata alone (log cut just before its timestamp_obtained entry, metadata digest
/// updated to the altered token): the TSA signature check catches the alteration.
fn altered_token_without_its_entry_fails_the_signature(
    logs: &Path,
    tsr: &Path,
    meta: &serde_json::Value,
) {
    let cut = tempfile::tempdir().unwrap();
    let covers = meta["covers_seq"].as_u64().unwrap();
    let kept: String = std::fs::read_to_string(logs.join("audit.jsonl"))
        .unwrap()
        .lines()
        .filter(|l| {
            serde_json::from_str::<serde_json::Value>(l).unwrap()["seq"].as_u64() <= Some(covers)
        })
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(cut.path().join("audit.jsonl"), kept).unwrap();
    std::fs::copy(tsr, cut.path().join(tsr.file_name().unwrap())).unwrap();
    std::fs::write(
        cut.path()
            .join(tsr.with_extension("json").file_name().unwrap()),
        meta.to_string(),
    )
    .unwrap();
    bin()
        .arg("verify-log")
        .arg(cut.path())
        .assert()
        .code(3)
        .stdout(predicate::str::contains("signature value does not verify"));
}

#[test]
fn trust_timestamp_signature_and_custody_with_test_pki() {
    let pki = tempfile::tempdir().unwrap();
    let Some((tsa, url)) = test_pki(pki.path()) else {
        return;
    };
    let out = tempfile::tempdir().unwrap();
    bin()
        .env_remove("RV_NO_TIMESTAMP")
        .env("NO_PROXY", "127.0.0.1")
        .env("RV_SIGN_PASSWORD", "test")
        .args(["analyze", "-i"])
        .arg(sample())
        .args([
            "--jurisdiction",
            "fr",
            "--tsa-url",
            &url,
            "--progress",
            "none",
            "--sign-cert",
        ])
        .arg(pki.path().join("examiner.p12"))
        .arg("-o")
        .arg(out.path())
        .assert()
        .code(0)
        .stdout(predicate::str::contains("timestamp: ok"));
    let logs = only_dir(&out.path().join("logs"));
    // The TSA's CMS signature is checked; the chain only with --tsa-ca.
    bin()
        .arg("verify-log")
        .arg(&logs)
        .assert()
        .code(0)
        .stdout(predicate::str::contains("covers entry"))
        .stdout(predicate::str::contains("TSA signature valid"))
        .stdout(predicate::str::contains("chain not checked"))
        .stdout(
            predicate::str::contains("covers entry")
                .and(predicate::str::contains("truncation not excluded")),
        );
    bin()
        .arg("verify-log")
        .arg(&logs)
        .arg("--tsa-ca")
        .arg(pki.path().join("ca.pem"))
        .assert()
        .code(0)
        .stdout(predicate::str::contains(
            "chain validated to O=Rakvor TEST,CN=Rakvor TEST CA",
        ))
        .stdout(
            predicate::str::is_match(
                r"truncation: entries up to #\d+ are anchored by the RFC 3161 timestamp \(timestamp-\d{5}\.json\); 3 entries after it \(timestamp_obtained, statistics_report_written, run_finished\) cannot be proven complete",
            )
            .unwrap(),
        )
        .stdout(predicate::str::contains("chain not checked").not());
    // The same in a case: said when it was not checked, silent when it was.
    let case = out.path().join("case");
    bin()
        .env_remove("RV_NO_TIMESTAMP")
        .env("NO_PROXY", "127.0.0.1")
        .args([
            "scan",
            "--progress",
            "none",
            "--case",
            "C-TSA",
            "--tsa-url",
            &url,
            "--case-dir",
        ])
        .arg(&case)
        .arg("-i")
        .arg(sample())
        .assert()
        .stdout(predicate::str::contains("timestamp: ok"));
    let not_checked = "timestamp authority was not checked against a trusted list";
    bin()
        .arg("verify-case")
        .arg(&case)
        .assert()
        .code(0)
        .stdout(predicate::str::contains(not_checked))
        .stdout(predicate::str::contains("final case-log entry: #"));
    bin()
        .arg("verify-case")
        .arg(&case)
        .arg("--tsa-ca")
        .arg(pki.path().join("ca.pem"))
        .assert()
        .code(0)
        .stdout(predicate::str::contains(not_checked).not());
    // Another CA does not vouch for this TSA.
    let other = tempfile::tempdir().unwrap();
    let py = std::env::var("RV_TEST_PYTHON").unwrap_or_else(|_| "python3".into());
    let made = std::process::Command::new(&py)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fake_tsa.py"))
        .arg("certs")
        .arg(other.path())
        .status()
        .unwrap();
    assert!(made.success());
    bin()
        .arg("verify-log")
        .arg(&logs)
        .arg("--tsa-ca")
        .arg(other.path().join("ca.pem"))
        .assert()
        .code(3)
        .stdout(predicate::str::contains("chain not validated"));
    bin()
        .arg("verify-log")
        .arg(&logs)
        .arg("--tsa-ca")
        .arg(other.path().join("missing.pem"))
        .assert()
        .code(1);
    sidecar_deletion_is_detected(
        &logs,
        &pki.path().join("ca.pem"),
        &other.path().join("ca.pem"),
    );
    let item = only_dir(&only_dir(&out.path().join("reports")).join("items"));
    for f in [
        "custody.json",
        "custody.fr.pdf",
        "custody.fr.html",
        "custody.en.pdf",
    ] {
        assert!(item.join(f).is_file(), "{}", f);
    }
    let pdf = std::fs::read(item.join("technical.en.pdf")).unwrap();
    assert!(String::from_utf8_lossy(&pdf).contains("/adbe.pkcs7.detached"));
    // Tampering with the token is detected.
    let tsr = std::fs::read_dir(&logs)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|x| x == "tsr"))
        .unwrap();
    let mut b = std::fs::read(&tsr).unwrap();
    // The last byte of a token is the last byte of the TSA's RSA signature value.
    let last = b.len() - 1;
    b[last] ^= 0xff;
    std::fs::write(&tsr, &b).unwrap();
    bin()
        .arg("verify-log")
        .arg(&logs)
        .assert()
        .code(3)
        .stdout(predicate::str::contains("missing or altered"));
    // Updating the digest in the metadata file does not help: the audit log's timestamp_obtained entry is what
    // the token is checked against, and the metadata now disagrees with it.
    let meta_path = tsr.with_extension("json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&meta_path).unwrap()).unwrap();
    meta["token_sha256"] =
        rv_imgauth_core::hash::hash_bytes(&b, rv_imgauth_core::HashAlgo::Sha256).into();
    std::fs::write(&meta_path, meta.to_string()).unwrap();
    bin()
        .arg("verify-log")
        .arg(&logs)
        .assert()
        .code(3)
        .stdout(predicate::str::contains("missing or altered"));
    altered_token_without_its_entry_fails_the_signature(&logs, &tsr, &meta);
    // Offline run: pending, then added later with `timestamp`.
    let out2 = tempfile::tempdir().unwrap();
    bin()
        .env_remove("RV_NO_TIMESTAMP")
        .args(["analyze", "-i"])
        .arg(sample())
        .args([
            "--tsa-url",
            "http://127.0.0.1:9/tsr",
            "--progress",
            "none",
            "-o",
        ])
        .arg(out2.path())
        .assert()
        // No high-severity finding in the inventory fixtures: a pending timestamp does not change the exit code.
        .code(0)
        .stdout(predicate::str::contains("timestamp: pending"));
    let logs2 = only_dir(&out2.path().join("logs"));
    bin()
        .env("NO_PROXY", "127.0.0.1")
        .args(["timestamp"])
        .arg(&logs2)
        .args(["--tsa-url", &url])
        .assert()
        .code(0);
    bin()
        .arg("verify-log")
        .arg(&logs2)
        .assert()
        .code(0)
        .stdout(predicate::str::contains("covers entry"));
    drop(tsa);
}

fn case_analyze(case: &Path) -> Command {
    let mut c = bin();
    c.args(["analyze", "--progress", "none", "--case-dir"])
        .arg(case);
    c
}

/// Analysis-role tools need registered evidence first: an intake run made through the core with the role set
/// explicitly (what the intake tool, rv-hashinv, does). Intake tools register through their own CLI.
fn seed_registry(case: &Path, case_id: &str, evidence: &Path) {
    let cfg = RunConfig {
        inputs: vec![evidence.to_path_buf()],
        algorithms: vec![HashAlgo::Sha256, HashAlgo::Md5],
        actor: "seed".into(),
        case_id: Some(case_id.into()),
        jurisdiction: "fr".into(),
        case_dir: Some(case.to_path_buf()),
        case_role: CaseRole::Intake,
        domain: light_analysis(),
        ..Default::default()
    };
    run(&cfg, &mut |_| {}, &AtomicBool::new(false)).unwrap();
}

/// Image analysis without maps or copy-move (seeding only needs the hashes), in the worker process so a
/// hostile sample can never take the test process down.
fn light_analysis() -> rv_imgauth_core::analyzer::DomainOptions {
    rv_imgauth_core::analyzer::DomainOptions {
        maps: vec![],
        copy_move: false,
        isolation: rv_imgauth_core::analyzer::Isolation::Subprocess {
            exe: PathBuf::from(env!("CARGO_BIN_EXE_rv-imgauth")),
        },
        ..Default::default()
    }
}

/// A small JPEG and a text file (no finding above info), so exit codes only reflect the case checks.
fn clean_evidence(dir: &Path) -> PathBuf {
    let ev = dir.join("evidence");
    std::fs::create_dir_all(&ev).unwrap();
    // A real (tiny, synthetic) JPEG, so the image analysis completes.
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/tiny.jpg"),
        ev.join("a-photo.jpg"),
    )
    .unwrap();
    std::fs::copy(sample().join("acta.txt"), ev.join("b-acta.txt")).unwrap();
    ev
}

/// The run folder printed on the "logs:" line of the summary.
fn run_folder(stdout: &[u8]) -> PathBuf {
    let text = String::from_utf8_lossy(stdout);
    let logs = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("logs:"))
        .expect("logs line")
        .trim();
    PathBuf::from(logs).parent().unwrap().to_path_buf()
}

#[test]
fn skipped_input_is_a_warning_in_a_verifiable_case() {
    let tmp = tempfile::tempdir().unwrap();
    let case = tmp.path().join("CASE-1");
    let ev = clean_evidence(tmp.path());
    seed_registry(&case, "CASE-1", &ev);
    let link = ev.join("outside");
    #[cfg(windows)]
    assert!(
        std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(&case)
            .status()
            .unwrap()
            .success()
    );
    #[cfg(unix)]
    std::os::unix::fs::symlink(&case, &link).unwrap();
    let out = case_analyze(&case)
        .arg("-i")
        .arg(&ev)
        .args(["--recursive", "--lang", "all"])
        .assert()
        .code(0)
        .stderr(predicate::str::contains("audit.jsonl"));
    let dir = run_folder(&out.get_output().stdout);
    let stats: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("reports/statistics.json")).unwrap())
            .unwrap();
    assert_eq!(stats["totals"]["items"], 2);
    assert_eq!(stats["totals"]["input_entries_skipped"], 1);
    for lang in ["en", "es", "fr"] {
        let html =
            std::fs::read_to_string(dir.join(format!("reports/statistics.{lang}.html"))).unwrap();
        let warning = rv_imgauth_core::i18n::catalog(lang)
            .label("input_entries_skipped")
            .replace("{count}", "1");
        assert!(html.contains(&warning));
    }
    bin()
        .arg("verify-log")
        .arg(dir.join("logs"))
        .assert()
        .code(0);
    bin().arg("verify-case").arg(&case).assert().code(0);
}

#[test]
fn case_folder_analysis_verify_case_and_tampering() {
    assert_eq!(
        CASE_ROLE,
        CaseRole::Analysis,
        "rv-imgauth is an analysis tool"
    );
    let tmp = tempfile::tempdir().unwrap();
    let case = tmp.path().join("CASE-1");
    let ev = clean_evidence(tmp.path());
    seed_registry(&case, "CASE-1", &ev);
    let out = case_analyze(&case)
        .args(["-i"])
        .arg(&ev)
        .args([
            "--case",
            "CASE-1",
            "--hash",
            "sha256,md5",
            "--jurisdiction",
            "co",
        ])
        .assert()
        .code(0)
        .stdout(predicate::str::contains(
            "case:   CASE-1 (analysis) verified 2, mismatched 0, not in registry 0",
        ))
        .get_output()
        .stdout
        .clone();
    assert!(!case.join("case-log.lock").exists(), "lock released");
    let run_dir = run_folder(&out);
    assert!(run_dir.starts_with(case.join("runs").join(TOOL)));
    assert!(
        run_dir.join("logs/audit.jsonl").is_file()
            && run_dir.join("reports/statistics.en.html").is_file()
    );
    // The case's jurisdiction (fr, set at creation) overrides --jurisdiction co for the custody form.
    let item = only_dir(&run_dir.join("reports/items"));
    let custody = std::fs::read_to_string(item.join("custody.fr.html")).unwrap();
    assert!(custody.contains("E000") && custody.contains("CASE-1"));
    bin().arg("verify-case").arg(&case).assert().code(0).stdout(
        predicate::str::contains("2 registered items, 2 runs verified").and(
            predicate::str::is_match(r"outputs: [1-9]\d* verified of [1-9]\d* recorded").unwrap(),
        ),
    );
    // verify-case re-hashes every run's recorded outputs: an edited report is named, exit 3.
    let stats = run_dir.join("reports/statistics.json");
    let saved = std::fs::read(&stats).unwrap();
    std::fs::write(&stats, b"{}\n").unwrap();
    bin()
        .arg("verify-case")
        .arg(&case)
        .assert()
        .code(3)
        .stdout(predicate::str::contains(
            "output reports/statistics.json: md5 differs from audit entry #",
        ));
    std::fs::write(&stats, saved).unwrap();
    // Viewing after the run goes to the run's review log; verify-case checks it and counts it, and a review
    // log copied from another run (wrong anchor) breaks the case.
    let logs = run_dir.join("logs");
    rv_imgauth_core::review::append(
        &logs,
        "Ana",
        "ui_map_viewed",
        serde_json::json!({"item": "a.jpg", "map": "maps/ela.png", "opacity": 0.5}),
    )
    .unwrap();
    bin()
        .arg("verify-case")
        .arg(&case)
        .assert()
        .code(0)
        .stdout(predicate::str::contains(
            "review logs: 1 entries, chains intact",
        ));
    bin()
        .arg("verify-log")
        .arg(&logs)
        .assert()
        .code(0)
        .stdout(predicate::str::contains(
            "review.jsonl: 1 entries, chain intact",
        ));
    let review = logs.join(rv_imgauth_core::review::REVIEW_FILE);
    let good = std::fs::read_to_string(&review).unwrap();
    std::fs::write(&review, good.replace("maps/ela.png", "maps/noise.png")).unwrap();
    bin()
        .arg("verify-case")
        .arg(&case)
        .assert()
        .code(3)
        .stdout(predicate::str::contains("review.jsonl"));
    bin()
        .arg("verify-log")
        .arg(&logs)
        .assert()
        .code(3)
        .stdout(predicate::str::contains("review.jsonl"));
    std::fs::write(&review, &good).unwrap();
    // The case id may be left out once the case exists; no input = every registered item.
    case_analyze(&case)
        .assert()
        .code(0)
        .stdout(predicate::str::contains("items: 2").and(predicate::str::contains("verified 2")));
    case_analyze(&case)
        .args(["--evidence", "e2"])
        .assert()
        .code(0)
        .stdout(predicate::str::contains("items: 1").and(predicate::str::contains("verified 1")));
    bin().arg("verify-case").arg(&case).assert().code(0);

    // Usage errors: another case's folder, unknown or malformed id, --evidence without --case-dir,
    // creation without --case, a case.json of another schema.
    case_analyze(&case)
        .args(["--case", "OTHER"])
        .assert()
        .code(2);
    case_analyze(&case)
        .args(["--evidence", "E0099"])
        .assert()
        .code(2);
    case_analyze(&case)
        .args(["--evidence", "7"])
        .assert()
        .code(2);
    bin()
        .args(["analyze", "--evidence", "E0001"])
        .assert()
        .code(2);
    case_analyze(&tmp.path().join("NEW"))
        .arg("-i")
        .arg(&ev)
        .assert()
        .code(2);
    let odd = tmp.path().join("ODD");
    std::fs::create_dir_all(&odd).unwrap();
    std::fs::write(odd.join("case.json"), r#"{"schema":"other/9"}"#).unwrap();
    case_analyze(&odd).arg("-i").arg(&ev).assert().code(2);
    bin().arg("verify-case").arg(tmp.path()).assert().code(1);

    // A tampered case log: verify-case exit 3, and the tool does not extend the case.
    let log = case.join("case-log.jsonl");
    let original = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, original.replacen("CASE-1", "CASE-X", 1)).unwrap();
    bin()
        .arg("verify-case")
        .arg(&case)
        .assert()
        .code(3)
        .stdout(predicate::str::contains("BROKEN"));
    let runs = |c: &Path| {
        std::fs::read_dir(c.join("runs").join(TOOL))
            .unwrap()
            .count()
    };
    let before = runs(&case);
    case_analyze(&case).arg("-i").arg(&ev).assert().code(3);
    assert_eq!(runs(&case), before, "no run folder in a broken case");
    std::fs::write(&log, &original).unwrap();
    // A tampered registry: detected through the digest recorded in the case log.
    let reg = case.join("evidence/registry.json");
    let text = std::fs::read_to_string(&reg).unwrap();
    std::fs::write(&reg, text.replacen("\"size\": ", "\"size\": 1", 1)).unwrap();
    bin()
        .arg("verify-case")
        .arg(&case)
        .assert()
        .code(3)
        .stdout(predicate::str::contains("registry.json"));
}

/// The certificate password typed at the interactive prompt is not echoed. The binary runs on a
/// pseudo-terminal (Python `pty`), so the old line-mode prompt would have echoed the typed text back.
#[cfg(unix)]
#[test]
fn certificate_password_prompt_does_not_echo() {
    let py = std::env::var("RV_TEST_PYTHON").unwrap_or_else(|_| "python3".into());
    if !std::process::Command::new(&py)
        .args(["-c", "import pty"])
        .status()
        .is_ok_and(|s| s.success())
    {
        eprintln!("skipping: no Python with pty ({})", py);
        return;
    }
    let out = tempfile::tempdir().unwrap();
    let script = r#"
import os, pty, sys, time
exe, args = sys.argv[1], sys.argv[1:]
pid, fd = pty.fork()
if pid == 0:
    os.environ["RV_NO_TIMESTAMP"] = "1"
    os.environ.pop("RV_SIGN_PASSWORD", None)
    os.execv(exe, args)
buf = b""
deadline = time.time() + 60
while b"password" not in buf.lower() and time.time() < deadline:
    try:
        buf += os.read(fd, 4096)
    except OSError:
        break
time.sleep(0.5)  # let the prompt switch echo off before typing
os.write(fd, b"typed-secret-123\n")
while True:
    try:
        chunk = os.read(fd, 4096)
    except OSError:
        break
    if not chunk:
        break
    buf += chunk
_, status = os.waitpid(pid, 0)
sys.stdout.write(buf.decode("utf-8", "replace"))
sys.stdout.write("\nEXIT=%d\n" % os.waitstatus_to_exitcode(status))
"#;
    let res = std::process::Command::new(&py)
        .arg("-c")
        .arg(script)
        .arg(assert_cmd::cargo::cargo_bin("rv-imgauth"))
        .args(["analyze", "-i"])
        .arg(sample())
        .args(["--progress", "none", "--sign-cert"])
        .arg(out.path().join("missing.p12"))
        .arg("-o")
        .arg(out.path())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&res.stdout);
    assert!(text.contains("input hidden"), "no prompt: {}", text);
    assert!(
        !text.contains("typed-secret-123"),
        "the password was echoed: {}",
        text
    );
    assert!(text.contains("EXIT=1"), "{}", text);
}

// ---- --intake hashinv: rv-imgauth runs the intake tool (rv-hashinv) first --------------------------

/// A stand-in rv-hashinv: prints `version` for --version and exits with `scan_exit` for anything else.
fn fake_hashinv(dir: &Path, version: &str, scan_exit: i32) -> PathBuf {
    #[cfg(windows)]
    {
        let p = dir.join("rv-hashinv.cmd");
        std::fs::write(
            &p,
            format!(
                "@echo off\r\nif \"%1\"==\"--version\" (echo rv-hashinv {version}& exit /b 0)\r\necho scan failed 1>&2\r\nexit /b {scan_exit}\r\n"
            ),
        )
        .unwrap();
        p
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join("rv-hashinv");
        std::fs::write(
            &p,
            format!(
                "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo \"rv-hashinv {version}\"; exit 0; fi\necho 'scan failed' >&2\nexit {scan_exit}\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }
}

#[test]
fn intake_option_rules_are_usage_errors() {
    let dir = tempfile::tempdir().unwrap();
    let case = dir.path().join("case");
    // needs --case-dir
    bin()
        .args(["analyze", "-i"])
        .arg(sample())
        .args(["--intake", "hashinv"])
        .assert()
        .code(2);
    // needs evidence to register
    bin()
        .args(["analyze", "--case-dir"])
        .arg(&case)
        .args(["--intake", "hashinv"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("needs the evidence to register"));
    // cannot be combined with --evidence
    bin()
        .args(["analyze", "-i"])
        .arg(sample())
        .arg("--case-dir")
        .arg(&case)
        .args(["--intake", "hashinv", "--evidence", "E0001"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains(
            "cannot be combined with --evidence",
        ));
    assert!(
        !case.exists(),
        "a refused run must not create the case folder"
    );
}

#[test]
fn intake_refuses_missing_old_or_failing_hashinv_and_analyses_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let case = dir.path().join("case");
    let run = |exe: &Path| {
        bin()
            .args(["analyze", "-i"])
            .arg(sample())
            .arg("--case-dir")
            .arg(&case)
            .args([
                "--case",
                "CASE-INTAKE",
                "--intake",
                "hashinv",
                "--hashinv-exe",
            ])
            .arg(exe)
            .assert()
            .code(1)
    };
    run(&dir.path().join("missing-rv-hashinv"))
        .stderr(predicate::str::contains("rv-hashinv not found"));
    let old = tempfile::tempdir().unwrap();
    run(&fake_hashinv(old.path(), "0.2.0", 0))
        .stderr(predicate::str::contains("needs rv-hashinv ≥ 0.3.0"));
    let failing = tempfile::tempdir().unwrap();
    run(&fake_hashinv(failing.path(), "0.3.1", 1)).stderr(predicate::str::contains(
        "intake failed (exit code 1); nothing was analysed",
    ));
    assert!(
        !case.join("runs").join(TOOL).exists(),
        "no rv-imgauth run may start when the intake did not finish"
    );
}

/// Full chain with the real rv-hashinv (set RV_HASHINV_TEST to its executable; skipped otherwise —
/// the repositories are separate, so CI provides it only when it can build rv-hashinv).
#[test]
fn intake_with_real_hashinv_registers_then_verifies_every_item() {
    let Some(exe) = std::env::var_os("RV_HASHINV_TEST").map(PathBuf::from) else {
        eprintln!("skipping: set RV_HASHINV_TEST to an rv-hashinv ≥ 0.3.0 executable");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let case = dir.path().join("case");
    let out = bin()
        .args(["analyze", "-i"])
        .arg(sample())
        .arg("--case-dir")
        .arg(&case)
        .args([
            "--case",
            "CASE-INTAKE",
            "--jurisdiction",
            "fr",
            "--intake",
            "hashinv",
            "--progress",
            "jsonl",
        ])
        .arg("--hashinv-exe")
        .arg(&exe)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(matches!(out.status.code(), Some(0) | Some(3)), "{stdout}");
    assert!(stdout.contains("\"event\":\"intake_started\""));
    assert!(stdout.contains("\"event\":\"intake_finished\""));
    assert!(
        !stdout.contains("\"status\":\"not_in_registry\""),
        "{stdout}"
    );
    assert!(!stdout.contains("\"status\":\"mismatch\""), "{stdout}");
    // Both tools' runs are in the case, and the delegation opens rv-imgauth's audit log.
    assert!(
        only_dir(&case.join("runs/rv-hashinv"))
            .join("reports")
            .is_dir()
    );
    let audit =
        std::fs::read_to_string(only_dir(&case.join("runs").join(TOOL)).join("logs/audit.jsonl"))
            .unwrap();
    assert!(audit.contains("\"action\":\"intake_delegated\""));
    assert!(audit.contains("\"sha256\""));
    bin().arg("verify-case").arg(&case).assert().code(0);
    std::process::Command::new(&exe)
        .args(["verify-case", "--rehash"])
        .arg(&case)
        .status()
        .map(|s| assert!(s.success()))
        .unwrap();
}

/// The help of `verify-log` promises no more than its output: the end of a log needs a record outside it.
#[test]
fn verify_log_help_says_when_truncation_is_not_excluded() {
    let out = bin().args(["verify-log", "--help"]).output().unwrap();
    let help = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(help.contains("truncation not excluded"), "{help}");
    assert!(!help.contains("edited, truncated"), "{help}");
}
