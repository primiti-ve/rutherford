#[test]
fn ui() {
    let t = trybuild::TestCases::new();

    t.pass("tests/cases/compile_pass.rs");
    t.compile_fail("tests/cases/compile_fail.rs");
}
