use super::{State, popup, sample};
use rune::{Env, Runtime};

fn click(rt: &mut Runtime<State>, key: &str) {
    rt.frame(0.);
    let (x, y) = rt.find(key).expect("Expected control");
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.02);
}

#[test]
fn menu_editor_keeps_actions_in_reach() {
    let mut state = State::new();
    sample(&mut state);
    let mut rt = Runtime::new(
        state,
        popup::view,
        (408., 570.),
        Env {
            system_dark: true,
            scale: 2.,
        },
    );
    click(&mut rt, "match-0");
    click(&mut rt, "copy-username");
    assert_eq!(rt.state.copied(), Some("alex-example"));
    assert_eq!(rt.state.message, "Copied");
    click(&mut rt, "reveal-password");
    assert!(rt.state.popup.reveal.is_some());
    click(&mut rt, "edit");
    assert!(rt.state.popup.reveal.is_none());
    click(&mut rt, "field-0");
    rt.key(rune::Key::Command('a').into());
    rt.frame(0.02);
    rt.state.message = "";
    rt.key(rune::Key::Command('c').into());
    rt.frame(0.02);
    assert_eq!(rt.state.copied(), Some("GitHub"));
    assert_eq!(rt.state.message, "Copied");
    click(&mut rt, "show-2");
    click(&mut rt, "generate");
    click(&mut rt, "cancel");
    assert!(!rt.state.popup.editing);
    click(&mut rt, "back");
    click(&mut rt, "add");
    click(&mut rt, "new-1");
    click(&mut rt, "save");
    assert_eq!(rt.state.message, "Enter a name.");
    click(&mut rt, "cancel");
}

#[test]
fn menu_codes_generator_and_settings() {
    let mut state = State::new();
    sample(&mut state);
    let mut rt = Runtime::new(
        state,
        popup::view,
        (408., 570.),
        Env {
            system_dark: false,
            scale: 2.,
        },
    );
    click(&mut rt, "Codes");
    assert!(rt.find("quick-code-0").is_some());
    click(&mut rt, "Generator");
    assert_eq!(rt.state.generated.len(), 24);
    click(&mut rt, "symbols");
    assert!(
        rt.state
            .generated
            .expose_secret(|v| v.bytes().all(|b| b.is_ascii_alphanumeric()))
    );
    click(&mut rt, "Settings");
    click(&mut rt, "time15");
    assert_eq!(rt.state.minutes, 15);
    assert!(rt.state.generated.is_empty());
}

#[test]
fn desktop_filters_and_reveals_are_scoped() {
    let mut state = State::new();
    sample(&mut state);
    let mut rt = Runtime::new(
        state,
        super::ui::view,
        (1080., 710.),
        Env {
            system_dark: true,
            scale: 2.,
        },
    );
    click(&mut rt, "reveal-password");
    assert_eq!(rt.state.reveal.as_deref(), Some("password"));
    click(&mut rt, "folder-work");
    assert!(rt.state.reveal.is_none());
    assert_eq!(rt.state.results().len(), 5);
    click(&mut rt, "folder-");
    assert_eq!(rt.state.results().len(), 4);
    click(&mut rt, "filter-0");
    assert_eq!(rt.state.results().len(), 12);
    click(&mut rt, "categories");
    assert!(rt.find("filter-5").is_none());
    click(&mut rt, "lock");
    assert!(rt.state.folders.is_empty());
}

#[test]
fn quick_access_filter_and_detail_preserve_desktop_selection() {
    let mut state = State::new();
    sample(&mut state);
    let mut rt = Runtime::new(
        state,
        popup::view,
        (408., 570.),
        Env {
            system_dark: false,
            scale: 2.,
        },
    );
    click(&mut rt, "filters");
    click(&mut rt, "SSH keys");
    click(&mut rt, "match-3");
    assert_eq!(rt.state.selected, Some(0));
    assert!(rt.find("copy-privateKey").is_none());
    click(&mut rt, "back");
    click(&mut rt, "Generator");
    click(&mut rt, "generate");
    assert_eq!(rt.state.generated.len(), 24);
    click(&mut rt, "lock");
    assert!(rt.state.items.is_empty());
    assert!(rt.state.generated.is_empty());
    assert!(rt.find("password").is_some());
    assert!(rt.find("lock").is_none());
}

#[test]
fn device_approval_uses_a_masked_code_field() {
    let mut state = State::new();
    state.step = 1;
    let mut rt = Runtime::new(
        state,
        popup::view,
        (408., 570.),
        Env {
            system_dark: true,
            scale: 1.,
        },
    );
    rt.frame(0.);
    assert!(rt.find("code").is_some());
    assert!(rt.find("lock").is_none());
    assert!(rt.find("password").is_none());
    click(&mut rt, "back");
    assert!(rt.find("email").is_some());
}

#[test]
fn clicks_switch_input_between_email_and_master_password() {
    let mut rt = Runtime::new(
        State::new(),
        popup::view,
        (408., 570.),
        Env {
            system_dark: false,
            scale: 2.,
        },
    );
    for (field, input) in [
        ("email", "demo@example.invalid"),
        ("password", "synthetic"),
        ("email", "x"),
    ] {
        click(&mut rt, field);
        rt.key(rune::KeyEvent {
            key: rune::Key::Text(input.to_owned()),
            mods: Default::default(),
        });
        rt.frame(0.02);
    }
    assert!(
        rt.state
            .password
            .expose_secret(|value| value == "synthetic")
    );
    assert_eq!(rt.state.email.text.len(), "demo@example.invalidx".len());
}

#[test]
fn fresh_login_has_one_automatic_sdk_encryption_flow() {
    let mut rt = Runtime::new(
        State::new(),
        popup::view,
        (408., 570.),
        Env {
            system_dark: true,
            scale: 1.,
        },
    );
    rt.frame(0.);
    assert!(rt.find("encryption-mode").is_none());
    assert!(rt.find("email").is_some() && rt.find("password").is_some());
}
