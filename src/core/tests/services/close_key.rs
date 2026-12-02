use peek_core::services::CloseKey;

#[test]
fn escape_or_the_inventory_key_is_a_close_key() {
    assert!(CloseKey::held(|key| key == 0x1B));
    assert!(CloseKey::held(|key| key == 0x45));
}

#[test]
fn no_key_or_another_key_is_no_close_key() {
    assert!(!CloseKey::held(|_| false));
    assert!(!CloseKey::held(|key| key == 0x10));
}

#[test]
fn a_press_while_a_screen_is_tracked_closes_on_that_screen_once() {
    let mut key = CloseKey::new();
    assert!(!key.step(false, true, true));
    assert!(key.step(true, true, true));
    assert!(!key.step(true, true, true));
}

#[test]
fn a_key_held_from_before_the_hover_never_closes() {
    let mut key = CloseKey::new();
    assert!(!key.step(true, false, false));
    assert!(!key.step(true, true, true));
    assert!(!key.step(true, true, true));
}

#[test]
fn a_press_seen_on_another_screen_closes_at_the_next_render_of_the_tracked_screen() {
    let mut key = CloseKey::new();
    assert!(!key.step(false, true, true));
    assert!(!key.step(true, true, false));
    assert!(key.step(true, true, true));
}

#[test]
fn a_press_is_forgotten_when_the_hover_ends_before_the_tracked_screen_renders() {
    let mut key = CloseKey::new();
    assert!(!key.step(true, true, false));
    assert!(!key.step(true, false, false));
    assert!(!key.step(true, true, true));
}

#[test]
fn a_release_and_a_new_press_close_again() {
    let mut key = CloseKey::new();
    assert!(key.step(true, true, true));
    assert!(!key.step(false, true, true));
    assert!(key.step(true, true, true));
}
