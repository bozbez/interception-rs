use interception::{raw, KeyState, ScanCode, Stroke};
use std::convert::TryFrom;

fn round_trip(code: u16, state: u16) -> Stroke {
    let input = raw::InterceptionKeyStroke {
        code,
        state,
        information: 0x1234_abcd,
    };
    let stroke = Stroke::try_from(input).unwrap();
    let output = raw::InterceptionKeyStroke::try_from(stroke).unwrap();
    assert_eq!(output.code, input.code);
    assert_eq!(output.state, input.state);
    assert_eq!(output.information, input.information);
    stroke
}

#[test]
fn abnt2_keys_round_trip() {
    for &(value, expected) in &[(0x73, ScanCode::AbntC1), (0x7e, ScanCode::AbntC2)] {
        for state in &[KeyState::DOWN, KeyState::UP] {
            assert!(matches!(
                round_trip(value, state.bits()),
                Stroke::Keyboard { code, .. } if code == expected
            ));
        }
    }
}

#[test]
fn unknown_codes_remain_distinguishable() {
    assert!(matches!(
        round_trip(0xffff, 0),
        Stroke::UnknownKeyboard { code: 0xffff, .. }
    ));
}

#[test]
fn unknown_state_bits_are_still_rejected() {
    let input = raw::InterceptionKeyStroke {
        code: 0xffff,
        state: 0x8000,
        information: 0,
    };
    assert!(Stroke::try_from(input).is_err());
}

#[test]
fn every_scan_code_round_trips() {
    for code in 0..=u16::MAX {
        round_trip(code, KeyState::E0.bits() | KeyState::UP.bits());
    }
}

#[test]
fn escape_is_still_a_named_key() {
    assert!(matches!(
        round_trip(0x01, 0),
        Stroke::Keyboard {
            code: ScanCode::Esc,
            ..
        }
    ));
}

#[test]
fn e1_is_distinct_from_e0_key_up() {
    let e1 = raw::InterceptionKeyState_INTERCEPTION_KEY_E1 as u16;
    assert_eq!(KeyState::E1.bits(), e1);
    assert!(!KeyState::E1.intersects(KeyState::E0 | KeyState::UP));
    round_trip(0x1d, e1);
    round_trip(0x1d, e1 | KeyState::UP.bits());
}
