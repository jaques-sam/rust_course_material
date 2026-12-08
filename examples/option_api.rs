use Validation::{Invalid, Valid};

struct ValidationError(String);

impl From<&ValidationError> for String {
    fn from(error: &ValidationError) -> Self {
        error.0.clone()
    }
}

#[derive(Debug)]
enum Validation {
    Valid,
    Invalid { errors: Vec<String> },
}

#[allow(clippy::obfuscated_if_else)] // the warning the slide talks about
fn validate_with_option_api(orig_errors: &[ValidationError]) -> Validation {
    // ANCHOR: then_some
    orig_errors.is_empty().then_some(Valid).unwrap_or(Invalid {
        errors: orig_errors.iter().map(Into::into).collect(),
    })
    // ANCHOR_END: then_some
}

fn validate_with_if(orig_errors: &[ValidationError]) -> Validation {
    // ANCHOR: if_else
    if orig_errors.is_empty() {
        Valid
    } else {
        Invalid {
            errors: orig_errors.iter().map(Into::into).collect(),
        }
    }
    // ANCHOR_END: if_else
}

fn main() {
    let errors = [ValidationError("name is empty".to_string())];
    println!("{:?}", validate_with_option_api(&errors));
    println!("{:?}", validate_with_if(&[]));
}
