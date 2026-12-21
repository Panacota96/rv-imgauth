//! The "How to use" panel (R-045): every field the GUI draws has its help in English, Spanish and French, no help
//! entry is orphaned, the registry matches the GUI source, the panel opens and closes with Escape (recorded), and
//! the quick guides' field reference is generated from the same data.
//!
//! Regenerate the guides' blocks after changing the help data:
//! `RAKVOR_BLESS_DOCS=1 cargo test -p rv-imgauth-gui --test help`.

use eframe::egui;
use rv_imgauth_gui::app::HashInvApp;
use rv_imgauth_gui::help::{self, Catalog};
use rv_imgauth_gui::help_fields::SCREENS;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{SystemTime, UNIX_EPOCH};

const LANGS: &[&str] = &["en", "es", "fr"];
const CATALOG: Catalog = |l| rv_imgauth_core::i18n::catalog(l).root();

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn frame(app: &mut HashInvApp, ctx: &egui::Context, events: Vec<egui::Event>) -> egui::FullOutput {
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 900.0),
        )),
        focused: true,
        events,
        ..Default::default()
    };
    let mut out = ctx.run_ui(raw, |ui| app.draw(ui));
    // Nothing is rendered: drop the font textures on purpose.
    out.textures_delta.clear();
    out
}

fn text_position(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
    match shape {
        egui::Shape::Text(text) if text.galley.text() == label => {
            Some(text.galley.rect.translate(text.pos.to_vec2()).center())
        }
        egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| text_position(s, label)),
        _ => None,
    }
}

fn click_label(a: &mut HashInvApp, ctx: &egui::Context, output: &egui::FullOutput, label: &str) {
    let pos = output
        .shapes
        .iter()
        .find_map(|shape| text_position(&shape.shape, label))
        .expect("help control is visible");
    let pointer = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(a, ctx, vec![egui::Event::PointerMoved(pos)]);
    frame(a, ctx, vec![pointer(true)]);
    frame(a, ctx, vec![pointer(false)]);
}

#[test]
fn switching_help_screens_is_audited_without_switching_the_form() {
    let mut app = HashInvApp::new();
    let ctx = egui::Context::default();
    app.open_help();
    frame(&mut app, &ctx, vec![]);
    let out = frame(&mut app, &ctx, vec![]);
    click_label(
        &mut app,
        &ctx,
        &out,
        CATALOG("en")["help"]["viewer"]["title"].as_str().unwrap(),
    );
    assert_eq!(app.help().shown_screen(), "viewer");
    assert!(!app.state().viewer.open);
    let (action, details) = app.state().ui_actions.last().unwrap();
    assert_eq!(action, "ui_help_screen_selected");
    assert_eq!(details["screen"], "viewer");
    assert!(details["at_utc"].is_string());
}

#[test]
fn help_data_is_complete_in_every_language_and_nothing_is_orphaned() {
    let problems = help::problems(CATALOG, SCREENS, LANGS);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    const EXTRA: &[help::Screen] = &[help::Screen {
        id: "other",
        fields: &[help::field("no_such_field", "start")],
    }];
    let p = help::problems(CATALOG, EXTRA, LANGS);
    assert!(
        p.iter()
            .any(|l| l.contains("no_such_field.meaning is missing"))
    );
    assert!(p.iter().any(|l| l.contains("help.main is orphaned")));
}

#[test]
fn registry_matches_the_gui_source() {
    let app = std::fs::read_to_string(root().join("src/gui/src/app.rs")).unwrap();
    let problems = help::source_problems(SCREENS, &[&app]);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    let bad = "x.field_tip(r, \"main\", \"nope\")";
    assert!(!help::source_problems(SCREENS, &[&app, bad]).is_empty());
}

#[test]
fn required_fields_are_marked_in_every_language() {
    let required_ids = ["evidence", "hashes", "out_dir"];
    for lang in LANGS {
        let mut h = help::Help::new(CATALOG, SCREENS);
        h.set_lang(lang);
        for screen in SCREENS {
            for f in screen.fields {
                let label = CATALOG(lang)["ui"][f.label].as_str().unwrap();
                let required = required_ids.contains(&f.id);
                assert_eq!(h.required(screen.id, f.id), required, "{lang}.{}", f.id);
                let suffix = if required { help::REQUIRED_MARK } else { "" };
                assert_eq!(h.field_label(screen.id, f.id), format!("{label}{suffix}"));
            }
        }
    }
}

#[test]
fn the_top_bar_button_opens_the_current_screen_and_escape_is_audited() {
    let mut a = HashInvApp::with_inputs([PathBuf::from("a.bin")]);
    check_button(&mut a, "main");
}
fn check_button(a: &mut HashInvApp, screen: &str) {
    let ctx = egui::Context::default();
    frame(a, &ctx, vec![]);
    let output = frame(a, &ctx, vec![]);
    assert!(!a.help().is_open());
    let label = CATALOG("en")["help"]["panel"]["open"].as_str().unwrap();
    click_label(a, &ctx, &output, label);
    assert!(a.help().is_open());
    assert_eq!(a.help().shown_screen(), screen);
    frame(
        a,
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(!a.help().is_open());
    let mut cfg = a.state().to_config().unwrap();
    let events: Vec<_> = cfg
        .preamble
        .iter()
        .filter(|(action, _)| action.starts_with("ui_help_"))
        .collect();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].0, "ui_help_opened");
    assert_eq!(events[1].0, "ui_help_closed");
    for (_, details) in events {
        assert_eq!(details["screen"], screen);
        assert!(details["at_utc"].as_str().is_some_and(|t| t.ends_with('Z')));
    }

    let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let dir = std::env::temp_dir().join(format!(
        "rv-imgauth-help-{}-{}",
        std::process::id(),
        unique.as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let input = dir.join("a.bin");
    std::fs::write(&input, b"headless audit fixture").unwrap();
    cfg.inputs = vec![input];
    cfg.out_dir = dir.clone();
    cfg.tsa_url = None;
    // The test binary is not the worker: analyse in process (a.bin is not an image anyway).
    cfg.domain.isolation = rv_imgauth_core::analyzer::Isolation::InProcess;
    let run = rv_imgauth_core::run(&cfg, &mut |_| {}, &AtomicBool::new(false));
    let audit = run.map(|run| {
        let path = run.log_dir.join("audit.jsonl");
        (
            rv_imgauth_core::audit::verify(&path),
            std::fs::read_to_string(path),
        )
    });
    std::fs::remove_dir_all(dir).unwrap();
    let (verified, contents) = audit.unwrap();
    assert!(verified.is_ok(), "{verified:?}");
    let actions: Vec<_> = contents
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .filter(|line| {
            line["action"]
                .as_str()
                .is_some_and(|action| action.starts_with("ui_help_"))
        })
        .collect();
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0]["action"], "ui_help_opened");
    assert_eq!(actions[1]["action"], "ui_help_closed");
    assert!(
        actions
            .iter()
            .all(|line| line["details"]["screen"] == screen)
    );
}

fn guide_path(lang: &str) -> PathBuf {
    match lang {
        "en" => root().join("docs/quick-guide.md"),
        l => root().join(format!("docs/quick-guide.{l}.md")),
    }
}

#[test]
fn quick_guides_field_reference_is_generated_from_the_help_data() {
    let bless = std::env::var_os("RAKVOR_BLESS_DOCS").is_some();
    for lang in LANGS {
        let p = guide_path(lang);
        // A Windows checkout may hold CRLF copies: compare the text, not the line endings.
        let doc = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
        let block = help::markdown(CATALOG, SCREENS, lang);
        let want = help::replace_block(&doc, &block).unwrap_or_else(|| {
            panic!(
                "{}: no {} ... {} block",
                p.display(),
                help::BEGIN,
                help::END
            )
        });
        if bless {
            std::fs::write(&p, &want).unwrap();
        } else {
            assert!(
                doc == want,
                "{} is out of date: run RAKVOR_BLESS_DOCS=1 cargo test -p rv-imgauth-gui --test help",
                p.display()
            );
        }
    }
}

/// The panel's own controls are drawn in help.rs (not scanned by the docs test): the guides name them.
#[test]
fn quick_guides_name_the_help_button_and_close() {
    for lang in LANGS {
        let doc = std::fs::read_to_string(guide_path(lang)).unwrap();
        for k in ["open", "close", "guide_open"] {
            let label = CATALOG(lang)["help"]["panel"][k].as_str().unwrap();
            assert!(
                doc.contains(&format!("**{label}**")),
                "{lang} quick guide lacks **{label}**"
            );
        }
    }
}

#[test]
fn drawn_fields_match_the_registry() {
    use rv_imgauth_gui::state::{EvidenceLink, GuiState, Outcome, Phase, ViewItem, ViewMode};
    use std::collections::BTreeSet;
    let mut drawn = BTreeSet::new();
    let mut draw = |state: GuiState| {
        let mut app = HashInvApp::from_state(state);
        let ctx = egui::Context::default();
        frame(&mut app, &ctx, vec![]);
        frame(&mut app, &ctx, vec![]);
        drawn.extend(app.help().drawn());
    };
    draw(GuiState::default());
    draw(GuiState {
        phase: Phase::Running,
        ..Default::default()
    });
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    let file = dir.join("metadata.json");
    std::fs::write(&file, b"{}").unwrap();
    let mut state = GuiState {
        phase: Phase::Finished,
        case_dir: dir.display().to_string(),
        inputs: vec![file.clone()],
        intake_report_dir: Some(dir.display().to_string()),
        warnings: vec!["warning".into()],
        outcome: Some(Outcome {
            items: 1,
            errors: 0,
            high: 0,
            medium: 0,
            low: 0,
            info: 0,
            report: dir.clone(),
            log_dir: dir.clone(),
        }),
        ..Default::default()
    };
    state.options.references.push(file.clone());
    state.evidence.push(EvidenceLink {
        index: 1,
        path: "image.jpg".into(),
        evidence_id: Some("E0001".into()),
        status: "verified".into(),
    });
    state.results.push(rv_imgauth_gui::state::ResultRow {
        index: 1,
        name: "image.jpg".into(),
        status: "ok".into(),
        findings: 0,
        top: None,
        maps: 0,
        evidence_id: None,
        viewer_item: Some(0),
    });
    draw(state);
    let mut v = GuiState {
        inputs: vec![file],
        ..Default::default()
    };
    v.viewer.items.push(ViewItem {
        name: "image.jpg".into(),
        dir,
        metadata: Some("metadata.json".into()),
        ..Default::default()
    });
    v.viewer.open_item(0);
    v.viewer.set_mode(ViewMode::Blend);
    let mut app = HashInvApp::from_state(v);
    check_button(&mut app, "viewer");
    drawn.extend(app.help().drawn());
    let expected: BTreeSet<_> = SCREENS
        .iter()
        .flat_map(|s| {
            s.fields
                .iter()
                .map(move |f| (s.id.to_string(), f.id.to_string()))
        })
        .filter(|(_, id)| {
            cfg!(windows) || !(id.starts_with("browse_") || id == "add_files" || id == "add_folder")
        })
        .collect();
    assert_eq!(expected, drawn);
}
