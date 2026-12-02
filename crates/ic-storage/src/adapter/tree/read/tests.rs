use super::*;

fn single_byte_pivot(byte: u8) -> ReadNode {
    ReadNode {
        bytes: vec![byte],
        entries: vec![ReadEntry {
            key: 0..1,
            value: ReadValue::Inline(1..1),
        }],
        children: vec![],
    }
}

#[test]
#[should_panic(expected = "invalid boolean encoding")]
fn search_rejects_an_invalid_boolean_pivot() {
    let _ = single_byte_pivot(2).search(&true);
}

#[test]
#[should_panic(expected = "invalid UTF-8 record")]
fn search_rejects_an_invalid_string_pivot() {
    let _ = single_byte_pivot(0xff).search(&String::new());
}
