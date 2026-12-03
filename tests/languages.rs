//! The window in every language built in: it draws in each one, its controls are named in it, and
//! a picture of each view is kept for checking that the words fit, in
//! `<CARGO_TARGET_TMPDIR>/languages/shots`. A test program of its own, with one test: the language
//! is the whole program's, and the window tests elsewhere find controls by their English names.

#[allow(dead_code)] // each test program uses part of it
mod common;

use std::path::{Path, PathBuf};

use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use mp4splitnjoin::app::App;
use mp4splitnjoin::settings::ThemeChoice;
use mp4splitnjoin::{language, t};
use serde_json::{Value, json};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("languages")
}

/// Command `id` with `args`, as a button or key would run it.
fn run(h: &mut Harness<'static, App>, id: &str, args: Value) {
    h.state_mut().control("run", &json!({"id": id, "args": args})).unwrap_or_else(|e| panic!("{id}: {e}"));
    h.run_steps(4);
}

fn picture(h: &mut Harness<'static, App>, tag: &str, view: &str) {
    let shots = dir().join("shots");
    std::fs::create_dir_all(&shots).unwrap();
    h.render().unwrap().save(shots.join(format!("{tag}-{view}.png"))).unwrap();
}

#[test]
fn the_window_draws_and_names_its_controls_in_every_language_built_in() {
    if !common::has_ffmpeg() {
        eprintln!("ffmpeg not on PATH: skipped");
        return;
    }
    let src = common::recording(&dir(), "languages.mp4", 12);
    let _drawing = common::drawing();
    let packs = language::available();
    assert_eq!(packs.iter().map(|p| p.0).collect::<Vec<_>>(), ["en", "ar", "es-419", "hi", "zh-Hans"], "the first release's languages, English first");
    for (tag, name) in packs {
        // the narrowest window, where the words have the least room
        let mut h = common::window(Some(src.clone()), ThemeChoice::Light, vec2(960.0, 600.0), true, |s| {
            s.language = Some(tag.to_owned());
            s.save_dir = Some(dir().join("unused"));
        });
        common::until(&mut h, "the first picture", App::has_picture);
        assert_eq!(language::current(), tag);
        for at in [3.0, 6.0, 9.0] {
            run(&mut h, "split.here", json!({"at": at}));
        }
        run(&mut h, "split.skip", json!({"part": 2}));
        h.get_by_label(&t!("toolbar-open-name"));
        h.get_by_label(&t!("export-parts", count = 3usize));
        picture(&mut h, tag, "split");

        run(&mut h, "mode.join", json!({}));
        for part in [1, 3, 4] {
            run(&mut h, "join.add", json!({"video": 1, "part": part}));
        }
        h.run_steps(30);
        h.get_by_label(&t!("split-bar-name", number = 1usize));
        picture(&mut h, tag, "join");

        h.get_by_label(&t!("toolbar-more")).click();
        h.run_steps(3);
        picture(&mut h, tag, "more");
        h.get_by_label(&t!("menu-language-open")).click();
        h.run_steps(3);
        h.get_by_label(&name);
        picture(&mut h, tag, "language");
        h.get_by_label(&t!("dialog-ok")).click();
        h.run_steps(2);
        h.get_by_label(&t!("toolbar-more")).click();
        h.run_steps(3);
        h.get_by_label(&t!("menu-about")).click();
        h.run_steps(3);
        // the link in the owner's story, whatever the words around it
        h.get_by_label("MP4Tools");
        picture(&mut h, tag, "about");
        // About's title and OK stay inside the window, however long the language makes it (the
        // title's text: the dialog has its name too)
        let title = h.get_by_role_and_label(egui::accesskit::Role::Label, &format!("MP4 Split N Join {}", env!("CARGO_PKG_VERSION"))).rect();
        let ok = h.get_by_label(&t!("dialog-ok")).rect();
        assert!(title.top() >= 0.0 && ok.bottom() <= 600.0, "{tag}: About's title at {title:?}, OK at {ok:?}");
    }
}
