use trybuild::TestCases;

#[test]
fn invariant_is_failing() {
    let t = TestCases::new();
    t.compile_fail("tests/invariant/invariant_is_failing.rs");

    /*
    let mut email = EmailString::new("foobar@corp.com").unwrap();
    // Should fail to compile because `as_mut` is not implemented
    //  let mut raw = email.as_mut();
    //                ^^^^^^^^^^^^^^
    let mut raw = email.as_mut();
    let mut invalid_email = "abc".to_owned();

    raw = &mut invalid_email;

    println!("EmailString with failed invariant: {raw}");
     */
}
