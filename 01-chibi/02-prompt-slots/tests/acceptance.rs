use prompt_slots::*;

#[test]
fn review_prompt() {
    assert_eq!(
        expand("review $2 in $1", &["lib", "diff"]),
        "review diff in lib"
    );
}

#[test]
fn literal() {
    assert_eq!(expand("$$1:$*:$?", &["$2", "π"]), "$1:$2 π:$?");
}

#[test]
fn indices() {
    assert_eq!(
        expand("$01/$10/$0/$9999999999999999999999999$", &["a"]),
        "a///$"
    );
}
