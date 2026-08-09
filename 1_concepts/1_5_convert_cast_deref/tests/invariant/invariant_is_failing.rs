use task_1_5::EmailString;

fn main() {
    let email = EmailString::new("foobar@corp.com").unwrap();
    // Should fail to compile because `as_mut` is not implemented
    //  let mut raw = email.as_mut();
    //                ^^^^^^^^^^^^^^
    let mut raw = email.as_mut();
    println!("raw: {:?}", raw);

    let mut invalid_email = "abc".to_owned();

    raw = &mut invalid_email;

    println!("EmailString with failed invariant, for incorrect email: '{raw}'");
}