use object::read::{Object, ObjectSection};

#[test]
fn xcoff_section_align_in_bytes() {
    let data = std::fs::read("testfiles/xcoff/base32.xcoff").unwrap();
    let file = object::File::parse(&*data).unwrap();
    let align = |name| file.section_by_name(name).unwrap().align();
    assert_eq!(align(".text"), 32);
    assert_eq!(align(".data"), 8);
}
