#[derive(Default, Debug)]
pub(super) struct Microwave {
    pub buttons: Vec<MicrowaveButton>,
}

#[derive(Debug)]
pub(super) enum MicrowaveButton {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Octal,
    Remove,
}

impl Microwave {
    pub fn new(buttons: Vec<MicrowaveButton>) -> Self {
        Self { buttons }
    }
}
